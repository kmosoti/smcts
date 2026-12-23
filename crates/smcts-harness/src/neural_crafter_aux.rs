use crate::a2ui::BackjumpArc;
use crate::a2ui_build::{build_symbolic_strata, crafter_env_model, emit_step_frame};
use crate::config::{AblationConfig, BUDGET_LADDER, TargetAnchorMode, TaskKind};
use crate::core_loop::sync_cell_lit;
use crate::crafter_plan::guided_segment;
use crate::features::{crafter_goal_anchor, crafter_subgoal_anchor};
use crate::features_rich::{crafter_goal_rich_obs, crafter_subgoal_rich_obs};
use crate::live_emitter::LiveEmitter;
use crate::neural_eval::{
    NeuralBackend, NeuralCemResult, NeuralPerfCounters, build_neural_latent_model,
};
use crate::schemas::{CrafterSubgoal, subgoal_fluent_id};
use crate::telemetry::PilotRecord;
use smcts_bridge::{CegarPolicy, CellRegistry, ConformalSchedule};
use smcts_core::frame::{ActionSchema, FluentSpec};
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{ActionId, CellId, Lit, Stage, VarId};
use smcts_core::{Directive, Observation, SmctsCore};
use smcts_jepa::{
    CRAFTER_ACTION_COUNT, DOMAIN_CRAFTER, ExclusionBox, LatentVec, NEURAL_LATENT_DIM,
    RICH_OBS_INPUT_DIM, pack_obs_input,
};
use smcts_verifier::{CrafterAction, CrafterEnv, CrafterSnapshot, CrafterTask, Tile};
use std::collections::BTreeMap;

/// Exact legality-sufficient Crafter state key for sound action-level `R-` masking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CrafterStateKey {
    pub x: u8,
    pub y: u8,
    pub facing: u8,
    pub front_tile: u8,
    pub cardinal_walkable: u8,
    pub adj_bits: u8,
    pub wood: u8,
    pub stone: u8,
    pub coal: u8,
    pub iron: u8,
    pub tool_bits: u8,
}

fn snap_patch_tile(snap: &CrafterSnapshot, dx: i8, dy: i8) -> Tile {
    let row = (2 + dy) as usize;
    let col = (2 + dx) as usize;
    snap.local_patch
        .get(row * 5 + col)
        .copied()
        .unwrap_or(Tile::Boundary)
}

#[must_use]
pub fn crafter_state_key(snap: &CrafterSnapshot) -> CrafterStateKey {
    let (fx, fy) = snap.facing.delta();
    let front_tile = snap_patch_tile(snap, fx, fy) as u8;
    const OFF: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let mut cardinal_walkable = 0u8;
    for (bit, &(dx, dy)) in OFF.iter().enumerate() {
        if snap_patch_tile(snap, dx, dy).is_walkable() {
            cardinal_walkable |= 1u8 << bit;
        }
    }
    let adj_t = OFF
        .iter()
        .any(|&(dx, dy)| snap_patch_tile(snap, dx, dy) == Tile::Table);
    let adj_f = OFF
        .iter()
        .any(|&(dx, dy)| snap_patch_tile(snap, dx, dy) == Tile::Furnace);
    let adj_bits = u8::from(adj_t) | (u8::from(adj_f) << 1);
    let inv = snap.inventory;
    let tool_bits = u8::from(inv.wood_pickaxe > 0)
        | (u8::from(inv.stone_pickaxe > 0) << 1)
        | (u8::from(inv.iron_pickaxe > 0) << 2)
        | (u8::from(inv.wood_sword > 0 || inv.stone_sword > 0 || inv.iron_sword > 0) << 3);
    CrafterStateKey {
        x: snap.player_x,
        y: snap.player_y,
        facing: snap.facing as u8,
        front_tile,
        cardinal_walkable,
        adj_bits,
        wood: inv.wood.min(5),
        stone: inv.stone.min(5),
        coal: inv.coal.min(2),
        iron: inv.iron.min(2),
        tool_bits,
    }
}

#[must_use]
pub fn crafter_allowed_mask(
    refuted: &BTreeMap<CrafterStateKey, [bool; CRAFTER_ACTION_COUNT]>,
    key: CrafterStateKey,
) -> Option<[bool; CRAFTER_ACTION_COUNT]> {
    let blocked = refuted.get(&key)?;
    let mut allowed = [true; CRAFTER_ACTION_COUNT];
    let mut open = 0usize;
    for a in 0..CRAFTER_ACTION_COUNT {
        if blocked[a] {
            allowed[a] = false;
        } else {
            open += 1;
        }
    }
    if open == 0 { None } else { Some(allowed) }
}

#[must_use]
pub fn select_crafter_candidate(
    env: &CrafterEnv,
    subgoal: CrafterSubgoal,
    cem_actions: &[usize],
    allow_oracle: bool,
    cell_blocked: bool,
    disagreement_stop: bool,
) -> Vec<CrafterAction> {
    let cem_acts: Vec<CrafterAction> = cem_actions
        .iter()
        .filter_map(|&idx| CrafterAction::from_index(idx as u8))
        .collect();
    if allow_oracle {
        let g = guided_segment(env, subgoal);
        if g.is_empty() { cem_acts } else { g }
    } else if cell_blocked || cem_acts.is_empty() {
        vec![CrafterAction::Noop]
    } else if disagreement_stop {
        vec![cem_acts[0]]
    } else {
        cem_acts
    }
}

#[allow(clippy::too_many_arguments)]
pub fn propose_crafter_candidate(
    core: &mut SmctsCore,
    q_cell_id: CellId,
    snap: &CrafterSnapshot,
    task: CrafterTask,
    subgoal: CrafterSubgoal,
    candidate: &[CrafterAction],
    fluents: &[FluentSpec],
    schemas: &[ActionSchema],
    goal_var: VarId,
    rung_budget: u32,
    last_encoded_stage: &mut Option<Stage>,
) -> Result<(Stage, VarId, Vec<ActionId>, Directive), String> {
    let st = core.stage();
    let sg_var = core.register_atom(AtomKind::Fluent(st, subgoal_fluent_id(subgoal)));
    let mut aids = Vec::with_capacity(candidate.len());
    for (idx, &a) in candidate.iter().enumerate() {
        let aid = ActionId(a.as_index() as u16);
        core.register_atom(AtomKind::Action(
            Stage(st.0.saturating_add(idx as u16)),
            aid,
        ));
        aids.push(aid);
    }
    let _ = sync_cell_lit(core, q_cell_id);
    let pkey = PhaseKey::from_bytes(
        &[snap.player_x, snap.player_y, snap.inventory.wood],
        &[task as u8, subgoal_fluent_id(subgoal).0 as u8],
        &rung_budget.to_le_bytes(),
    );
    let need_frame = last_encoded_stage.is_none_or(|prev| st.0 > prev.0);
    if need_frame {
        *last_encoded_stage = Some(st);
    }
    let next_dir = core
        .step(Observation::CandidateProposed {
            actions: aids.clone(),
            cells: vec![q_cell_id],
            segment_fluents: if need_frame {
                fluents.to_vec()
            } else {
                Vec::new()
            },
            segment_actions: if need_frame {
                schemas.to_vec()
            } else {
                Vec::new()
            },
            goal_lits: vec![Lit::pos(goal_var)],
            phase_key: pkey,
        })
        .map_err(|e| format!("neural crafter propose: {e}"))?;
    Ok((st, sg_var, aids, next_dir))
}

#[must_use]
pub fn budget_ladder_upto(max_budget: u32) -> Vec<u32> {
    BUDGET_LADDER
        .iter()
        .copied()
        .filter(|&b| b <= max_budget)
        .collect()
}

#[must_use]
pub fn make_conformal_schedule(
    eff_q: f32,
    config: AblationConfig,
    annealed: bool,
) -> ConformalSchedule {
    if annealed {
        ConformalSchedule::budget_annealed(eff_q, 64, 0.50)
    } else if config.conformal_enabled() {
        ConformalSchedule::fixed(eff_q)
    } else {
        ConformalSchedule::fixed(0.0)
    }
}

#[must_use]
pub fn make_cegar_policy(config: AblationConfig) -> CegarPolicy {
    if config.cegar_d_max() > 0 {
        CegarPolicy::phase1_hysteresis()
    } else {
        CegarPolicy::eager()
    }
}

pub fn resolve_crafter_anchor(
    backend: &NeuralBackend<'_>,
    snap: &CrafterSnapshot,
    subgoal: CrafterSubgoal,
    patch: &[u8],
    z_cell: LatentVec,
    mode: TargetAnchorMode,
    perf: &mut NeuralPerfCounters,
) -> Result<Option<LatentVec>, String> {
    if mode == TargetAnchorMode::None {
        return Ok(None);
    }
    if mode == TargetAnchorMode::Current {
        return Ok(Some(z_cell));
    }
    let g_z = if backend.ckpt().arch.input_dim == RICH_OBS_INPUT_DIM {
        let rich = match mode {
            TargetAnchorMode::Subgoal => crafter_subgoal_rich_obs(snap, subgoal),
            TargetAnchorMode::Terminal => crafter_goal_rich_obs(snap),
            TargetAnchorMode::Current | TargetAnchorMode::None => unreachable!(),
        };
        backend.encode_slice(&rich, DOMAIN_CRAFTER, perf)?
    } else {
        let raw = match mode {
            TargetAnchorMode::Subgoal => crafter_subgoal_anchor(snap, subgoal),
            TargetAnchorMode::Terminal => crafter_goal_anchor(snap),
            TargetAnchorMode::Current | TargetAnchorMode::None => unreachable!(),
        };
        let g_obs = pack_obs_input(&raw, patch);
        backend.encode_domain(&g_obs, DOMAIN_CRAFTER, perf)?
    };
    Ok(Some(backend.ckpt().project_to_cell(&g_z)))
}

#[allow(clippy::too_many_arguments)]
pub fn build_crafter_record(
    task: CrafterTask,
    cfg_label: &str,
    rung_budget: u32,
    seed: u64,
    env: &CrafterEnv,
    predictor_evals: usize,
    verifier_calls: usize,
    symbolic_ns: u64,
    ood_events: usize,
    core: &SmctsCore,
) -> PilotRecord {
    PilotRecord {
        env: "crafter".to_string(),
        task: TaskKind::Crafter(task).as_str().to_string(),
        config: cfg_label.to_string(),
        epsilon: 0.0,
        budget: rung_budget,
        seed,
        solved: env.is_task_solved(),
        steps: u32::from(env.snapshot().step),
        predictor_step_evals: predictor_evals,
        verifier_calls,
        symbolic_cpu_ns: symbolic_ns,
        ood_events,
        cegar_splits: core.stats().cegar_splits,
        core_clauses: core.neg_core().len(),
        cache_evictions: core.neg_cache().eviction_count(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn emit_crafter_step_frame(
    em: &mut LiveEmitter,
    backend_name: &str,
    task: CrafterTask,
    cfg_label: &str,
    env: &CrafterEnv,
    core: &SmctsCore,
    registry: &CellRegistry,
    last_cut: Option<BackjumpArc>,
    z_neural: &[f32; NEURAL_LATENT_DIM],
    z_cell: &LatentVec,
    mu_prior: &LatentVec,
    cem_res: &NeuralCemResult,
    exclusions: &[ExclusionBox],
    config: AblationConfig,
    margin: f32,
    ood_events: usize,
) {
    let cur_snap = env.snapshot();
    let cl = build_neural_latent_model(
        z_neural, z_cell, mu_prior, cem_res, exclusions, config, margin, ood_events,
    );
    emit_step_frame(
        Some(em),
        0,
        "neural_crafter_step",
        "Grid2D",
        crafter_env_model(env, &cur_snap),
        build_symbolic_strata(core, registry, last_cut),
        cl,
        format!("neural:{backend_name}/{task:?} {cfg_label}"),
        cfg_label,
        0.0,
        cur_snap.solved,
        serde_json::json!({"step": cur_snap.step, "backend": backend_name}),
    );
}
