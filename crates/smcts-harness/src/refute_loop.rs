use crate::a2ui::BackjumpArc;
use crate::config::AblationConfig;
use crate::core_loop::sync_cell_lit;
use smcts_bridge::{
    CegarOutcome, CegarPolicy, CellRegistry, HyperCell, classify_and_refine_with_policy,
};
use smcts_core::provenance::AtomKind;
use smcts_core::types::{ActionId, Exactness, Lit, Stage};
use smcts_core::{BacktrackMode, Directive, Mode, Observation, RMinusMode, SmctsCore};
use smcts_jepa::LatentVec;
use smcts_jepa::embed::l2_distance;
use std::time::Instant;

#[allow(clippy::too_many_arguments)]
pub fn handle_refutation(
    core: &mut SmctsCore,
    registry: &mut CellRegistry,
    config: AblationConfig,
    q_cell: &HyperCell,
    stage: Stage,
    action_ids: &[ActionId],
    z_good: &LatentVec,
    z_bad_raw: &LatentVec,
    spurious_candidate: bool,
    symbolic_ns: &mut u64,
) -> Result<(Option<Lit>, Option<BackjumpArc>), String> {
    handle_refutation_at_step(
        core,
        registry,
        config,
        q_cell,
        stage,
        action_ids,
        None,
        z_good,
        z_bad_raw,
        spurious_candidate,
        CegarPolicy::eager(),
        &[],
        0,
        symbolic_ns,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn handle_refutation_with_policy(
    core: &mut SmctsCore,
    registry: &mut CellRegistry,
    config: AblationConfig,
    q_cell: &HyperCell,
    stage: Stage,
    action_ids: &[ActionId],
    z_good: &LatentVec,
    z_bad_raw: &LatentVec,
    spurious_candidate: bool,
    policy: CegarPolicy,
    extra_witnesses: &[([f32; 24], bool)],
    rung_budget: u32,
    symbolic_ns: &mut u64,
) -> Result<(Option<Lit>, Option<BackjumpArc>), String> {
    handle_refutation_at_step(
        core,
        registry,
        config,
        q_cell,
        stage,
        action_ids,
        None,
        z_good,
        z_bad_raw,
        spurious_candidate,
        policy,
        extra_witnesses,
        rung_budget,
        symbolic_ns,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn handle_refutation_at_step(
    core: &mut SmctsCore,
    registry: &mut CellRegistry,
    config: AblationConfig,
    q_cell: &HyperCell,
    stage: Stage,
    action_ids: &[ActionId],
    violating_step: Option<usize>,
    z_good: &LatentVec,
    z_bad_raw: &LatentVec,
    spurious_candidate: bool,
    policy: CegarPolicy,
    extra_witnesses: &[([f32; 24], bool)],
    rung_budget: u32,
    symbolic_ns: &mut u64,
) -> Result<(Option<Lit>, Option<BackjumpArc>), String> {
    let mut z_bad = *z_bad_raw;
    if l2_distance(&z_bad, z_good) < 1e-4 {
        z_bad[0] = (z_bad[0] + 0.35).clamp(0.0, 1.0);
    }
    let t_ref = Instant::now();
    let mut mid_lit_opt = None;
    let mut last_cut = None;
    let conflict_lits = if !action_ids.is_empty() && config.backtrack_mode() != BacktrackMode::None
    {
        let cut_idx = violating_step
            .unwrap_or_else(|| action_ids.len().saturating_sub(1))
            .min(action_ids.len().saturating_sub(1));
        if cut_idx >= 1 {
            let prev_idx = cut_idx.saturating_sub(1);
            let prev_v = core.register_atom(AtomKind::Action(
                Stage(stage.0.saturating_add(prev_idx as u16)),
                action_ids[prev_idx],
            ));
            let viol_v = core.register_atom(AtomKind::Action(
                Stage(stage.0.saturating_add(cut_idx as u16)),
                action_ids[cut_idx],
            ));
            mid_lit_opt = Some(Lit::pos(if cut_idx + 1 < action_ids.len() {
                viol_v
            } else {
                prev_v
            }));
            last_cut = Some(BackjumpArc {
                conflict_level: core.provenance().get(viol_v).map_or(0, |p| p.level.0),
                jump_level: core.provenance().get(prev_v).map_or(0, |p| p.level.0),
                asserting_lit: format!(
                    "!A({},{})",
                    stage.0 + cut_idx as u16,
                    action_ids[cut_idx].0
                ),
                lbd: 2,
                chrono: config.backtrack_mode() == BacktrackMode::ChronoBt,
            });
            vec![Lit::neg(prev_v), Lit::neg(viol_v)]
        } else {
            vec![Lit::neg(
                core.register_atom(AtomKind::Action(stage, action_ids[0])),
            )]
        }
    } else {
        vec![sync_cell_lit(core, q_cell.id).negate()]
    };
    let can_refine = spurious_candidate && q_cell.depth < config.cegar_d_max();
    let ref_dir = core
        .step(Observation::Refuted {
            conflict_lits,
            cell_id: Some(q_cell.id),
            exactness: Exactness::Proved,
            spurious_candidate: can_refine,
        })
        .map_err(|e| format!("core refute error: {e}"))?;
    if let Directive::RequestRefine { cell_id, .. } = ref_dir {
        let left_id = registry.allocate_id();
        let right_id = registry.allocate_id();
        let default_wits = [(*z_good, true), (z_bad, false)];
        let wits = if extra_witnesses.is_empty() {
            &default_wits[..]
        } else {
            extra_witnesses
        };
        match classify_and_refine_with_policy(q_cell, wits, left_id, right_id, policy)
            .map_err(|e| format!("cegar refine error: {e}"))?
        {
            CegarOutcome::SpuriousSplit {
                parent,
                left,
                right,
                ..
            } => {
                let l_lit = sync_cell_lit(core, left.id);
                let r_lit = sync_cell_lit(core, right.id);
                let mut arena_copy = core.arena().clone();
                let _ = registry.apply_split(parent, left, right, &mut arena_copy);
                let left_has_pos = wits.iter().any(|(w, ok)| *ok && left.contains(w));
                let left_has_neg = wits.iter().any(|(w, ok)| !*ok && left.contains(w));
                let right_has_pos = wits.iter().any(|(w, ok)| *ok && right.contains(w));
                let right_has_neg = wits.iter().any(|(w, ok)| !*ok && right.contains(w));
                // Only ban a child as proved infeasible when it has negative witness(es)
                // and zero positive/feasible witnesses; never unconditionally ban `right`.
                let refutation_lits = if right_has_neg && !right_has_pos {
                    Some(vec![r_lit.negate()])
                } else if left_has_neg && !left_has_pos {
                    Some(vec![l_lit.negate()])
                } else {
                    None
                };
                let _ = core.step(Observation::RefinedCells {
                    parent_cell: parent,
                    child_cells: vec![left.id, right.id],
                    resolved: true,
                    refutation_lits,
                    exactness: Exactness::Proved,
                });
            }
            CegarOutcome::ConcreteRefutation {
                cell_id: cid,
                exactness,
            } => {
                let c_lit = sync_cell_lit(core, cid);
                let eff_exact = if exactness == Exactness::Budget(0) && rung_budget > 0 {
                    Exactness::Budget(rung_budget)
                } else {
                    exactness
                };
                let has_pos = wits.iter().any(|(_, ok)| *ok);
                let neg_cnt = wits.iter().filter(|(_, ok)| !*ok).count();
                let min_neg = policy.min_neg_witnesses.max(2);
                let committed_pos = core.provenance().eval_lit(c_lit) == Some(true);
                let defer_ban = committed_pos
                    || (q_cell.depth < config.cegar_d_max()
                        && ((has_pos && exactness == Exactness::Budget(0))
                            || (!has_pos && neg_cnt < min_neg)));
                let _ = core.step(Observation::RefinedCells {
                    parent_cell: cell_id,
                    child_cells: Vec::new(),
                    resolved: true,
                    refutation_lits: if defer_ban {
                        None
                    } else {
                        Some(vec![c_lit.negate()])
                    },
                    exactness: eff_exact,
                });
            }
        }
    }
    *symbolic_ns += t_ref.elapsed().as_nanos() as u64;
    Ok((mid_lit_opt, last_cut))
}

pub fn record_budget_timeout(
    core: &mut SmctsCore,
    registry: &mut CellRegistry,
    config: AblationConfig,
    rung_budget: u32,
    symbolic_ns: &mut u64,
) {
    if matches!(core.mode(), Mode::Halt(_)) || config.r_minus_mode() == RMinusMode::None {
        return;
    }
    let t_b = Instant::now();
    let b_cell = registry.allocate_id();
    let b_var = core.register_atom(AtomKind::Cell(b_cell));
    let aux_var = core.register_atom(AtomKind::AuxMutex(core.stage(), u16::MAX));
    let mut arena_copy = core.arena().clone();
    registry.register_cell(HyperCell::unit_hypercube(b_cell), &mut arena_copy);
    let _ = core.step(Observation::BudgetTimeout {
        budget: rung_budget,
        blocking_lits: vec![Lit::neg(b_var), Lit::neg(aux_var)],
        cell_id: Some(b_cell),
    });
    *symbolic_ns += t_b.elapsed().as_nanos() as u64;
}
