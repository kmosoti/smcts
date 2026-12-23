use crate::a2ui::BackjumpArc;
use crate::config::{AblationConfig, ExecMode, TaskKind};
use crate::core_loop::handle_refutation_at_step;
use crate::crafter_plan::{is_benign_facing_turn, is_concrete_violation};
use crate::features_rich::crafter_highest_milestone;
use crate::live_emitter::LiveEmitter;
use crate::neural_crafter_aux::{CrafterStateKey, crafter_state_key};
use crate::neural_diag::CrafterEpisodeDiag;
use crate::neural_eval::{NeuralBackend, NeuralPerfCounters, NeuralRunOptions, push_cell_witness};
use crate::telemetry::PilotRecord;
use smcts_bridge::{CegarPolicy, CellRegistry, HyperCell};
use smcts_core::types::{ActionId, CellId, Lit, Stage, VarId};
use smcts_core::{Observation, SmctsCore};
use smcts_jepa::{CRAFTER_ACTION_COUNT, LatentVec};
use smcts_verifier::{CrafterAction, CrafterEnv, CrafterSnapshot, CrafterTask};
use std::collections::BTreeMap;

#[allow(clippy::too_many_arguments)]
pub fn run_neural_crafter(
    backend: &NeuralBackend<'_>,
    ensemble: &[NeuralBackend<'_>],
    task: CrafterTask,
    config: AblationConfig,
    opts: NeuralRunOptions,
    max_budget: u32,
    seed: u64,
    perf: &mut NeuralPerfCounters,
    emitter: Option<&mut LiveEmitter>,
) -> Result<Vec<PilotRecord>, String> {
    let (recs, _) = crate::neural_crafter::run_neural_crafter_with_diag(
        backend, ensemble, task, config, opts, max_budget, seed, perf, emitter,
    )?;
    Ok(recs)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_crafter_diag(
    task: CrafterTask,
    cfg_label: &str,
    seed: u64,
    rec: &PilotRecord,
    max_milestone: u8,
    rejected_plans: u32,
    prefix_steps: u32,
    r_minus_blocks: u32,
) -> CrafterEpisodeDiag {
    CrafterEpisodeDiag {
        task: TaskKind::Crafter(task).as_str().to_string(),
        config: cfg_label.to_string(),
        seed,
        budget: rec.budget,
        solved: rec.solved,
        steps: rec.steps,
        highest_milestone: max_milestone,
        rejected_plans,
        prefix_steps_executed: prefix_steps,
        r_minus_blocks,
        cegar_splits: rec.cegar_splits,
    }
}

pub(crate) type CrafterHintKey = (u8, CrafterStateKey);

pub(crate) struct CrafterVerifyState<'a> {
    pub env: &'a mut CrafterEnv,
    pub core: &'a mut SmctsCore,
    pub registry: &'a mut CellRegistry,
    pub witnesses: &'a mut BTreeMap<CellId, Vec<([f32; 24], bool)>>,
    pub refuted_actions: &'a mut BTreeMap<CrafterStateKey, [bool; CRAFTER_ACTION_COUNT]>,
    pub verified_hints: &'a mut BTreeMap<CrafterHintKey, usize>,
    pub max_milestone: &'a mut u8,
    pub failed_attempts: &'a mut u32,
    pub rejected_plans: &'a mut u32,
    pub prefix_steps: &'a mut u32,
    pub verifier_calls: &'a mut usize,
    pub symbolic_ns: &'a mut u64,
    pub pending_mid_lit: &'a mut Option<Lit>,
    pub last_cut: &'a mut Option<BackjumpArc>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn verify_and_apply_crafter(
    s: &mut CrafterVerifyState<'_>,
    snap: &CrafterSnapshot,
    candidate: &[CrafterAction],
    aids: &[ActionId],
    q_cell: &HyperCell,
    st: Stage,
    sg_var: VarId,
    goal_var: VarId,
    z_cell: &LatentVec,
    hkey: CrafterHintKey,
    skey: CrafterStateKey,
    config: AblationConfig,
    policy: CegarPolicy,
    exec_mode: ExecMode,
    eff_excl: bool,
    cell_blocked: bool,
    rung_budget: u32,
) -> Result<(), String> {
    *s.verifier_calls += 1;
    let check = s.env.verify_segment(candidate);
    let hard_fail = !check.ok && !is_benign_facing_turn(candidate, &check.violations);
    let first_viol = check.violations.first().map(|v| v.step_index);
    let prefix_len = if hard_fail && exec_mode == ExecMode::Prefix {
        first_viol.unwrap_or(0)
    } else {
        0
    };
    if !hard_fail || prefix_len > 0 {
        let exec_slice = if prefix_len > 0 {
            &candidate[..prefix_len]
        } else {
            candidate
        };
        for &act in exec_slice {
            let _ = s.env.step(act);
            if s.env.is_task_solved() || !s.env.snapshot().alive {
                break;
            }
        }
        if prefix_len > 0 {
            *s.prefix_steps += prefix_len as u32;
            let mid_snap = s.env.snapshot();
            let bad_act = candidate[prefix_len].as_index();
            if eff_excl && bad_act < CRAFTER_ACTION_COUNT {
                s.refuted_actions
                    .entry(crafter_state_key(&mid_snap))
                    .or_insert([false; CRAFTER_ACTION_COUNT])[bad_act] = true;
            }
        }
        let after = s.env.snapshot();
        *s.max_milestone = (*s.max_milestone).max(crafter_highest_milestone(&after));
        let progressed = after.task_progress_pct > snap.task_progress_pct
            || after.inventory.wood > snap.inventory.wood
            || after.inventory.stone > snap.inventory.stone
            || after.inventory.coal > snap.inventory.coal
            || after.inventory.iron > snap.inventory.iron
            || after.inventory.wood_pickaxe > snap.inventory.wood_pickaxe
            || after.inventory.stone_pickaxe > snap.inventory.stone_pickaxe
            || after.inventory.iron_pickaxe > snap.inventory.iron_pickaxe
            || after.tables_placed > snap.tables_placed
            || after.furnaces_placed > snap.furnaces_placed;
        if progressed && let Some(&first_act) = exec_slice.first() {
            s.verified_hints.insert(hkey, first_act.as_index());
        }
        let solved = s.env.is_task_solved();
        let next_st = Stage(st.0.saturating_add(exec_slice.len().max(1) as u16));
        let committed = if solved {
            vec![Lit::pos(sg_var), Lit::pos(goal_var)]
        } else {
            vec![Lit::pos(sg_var)]
        };
        let _ = s.core.step(Observation::Verified {
            goal_reached: solved,
            committed_lits: committed,
            next_stage: next_st,
        });
        push_cell_witness(s.witnesses, q_cell.id, *z_cell, true);
    } else {
        *s.failed_attempts += if exec_mode == ExecMode::OpenLoop {
            2
        } else {
            1
        };
        *s.rejected_plans += 1;
        if eff_excl
            && first_viol.unwrap_or(0) == 0
            && let Some(&a0) = candidate.first()
        {
            let ai = a0.as_index();
            if ai < CRAFTER_ACTION_COUNT {
                s.refuted_actions
                    .entry(skey)
                    .or_insert([false; CRAFTER_ACTION_COUNT])[ai] = true;
            }
        }
        push_cell_witness(s.witnesses, q_cell.id, *z_cell, false);
        let cell_wits = s.witnesses.get(&q_cell.id).map_or(&[][..], Vec::as_slice);
        let has_pos = cell_wits.iter().any(|(_, ok)| *ok);
        let spurious = has_pos || !is_concrete_violation(&check.violations) || cell_blocked;
        let splits_before = s.core.stats().cegar_splits;
        let (mid, cut) = handle_refutation_at_step(
            s.core,
            s.registry,
            config,
            q_cell,
            st,
            aids,
            first_viol,
            z_cell,
            z_cell,
            spurious,
            policy,
            cell_wits,
            rung_budget,
            s.symbolic_ns,
        )?;
        if s.core.stats().cegar_splits > splits_before
            && let Some(old_wits) = s.witnesses.remove(&q_cell.id)
        {
            for (pt, ok) in old_wits {
                if let Some(child) = s
                    .registry
                    .active_cells()
                    .into_iter()
                    .find(|c| c.contains(&pt))
                {
                    push_cell_witness(s.witnesses, child.id, pt, ok);
                }
            }
        }
        *s.pending_mid_lit = mid;
        if cut.is_some() {
            *s.last_cut = cut;
        }
    }
    Ok(())
}
