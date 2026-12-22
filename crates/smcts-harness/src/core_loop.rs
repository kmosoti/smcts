use crate::a2ui::BackjumpArc;
use crate::config::AblationConfig;
use crate::features::{active_exclusions_from_clauses, point_box_around};
use smcts_bridge::{
    CegarOutcome, CegarPolicy, CellRegistry, HyperCell, classify_and_refine_with_policy,
};
use smcts_core::SmctsCore;
use smcts_core::provenance::AtomKind;
use smcts_core::types::{ActionId, CellId, Exactness, Lit, Stage};
use smcts_core::{BacktrackMode, Directive, Mode, Observation, RMinusMode};
use smcts_jepa::embed::l2_distance;
use smcts_jepa::{CemConfig, ExclusionBox, LatentVec};
use std::time::Instant;

pub struct RolloutContext {
    pub exclusions: Vec<ExclusionBox>,
    pub stale_budget_clauses: usize,
    pub warm_start_hit: bool,
    pub hint_action: Option<ActionId>,
}

pub fn parse_rollout_directive(
    core: &SmctsCore,
    registry: &CellRegistry,
    directive: Directive,
    margin: f32,
    pending_mid_lit: Option<Lit>,
) -> Result<Option<RolloutContext>, String> {
    let Directive::RequestRollout {
        clamped_lits,
        excluded_clauses,
        phase_hints,
        ..
    } = directive
    else {
        if matches!(directive, Directive::Done(_)) {
            return Ok(None);
        }
        return Err("expected RequestRollout directive".to_string());
    };

    let exclusions = active_exclusions_from_clauses(core, &excluded_clauses, registry, margin);
    let stale_budget_clauses = excluded_clauses
        .iter()
        .filter(|c| !c.exactness.is_proved())
        .count();
    let warm_start_hit = pending_mid_lit.is_some_and(|mid| clamped_lits.contains(&mid));
    let hint_action = phase_hints.iter().find_map(|&(var, pol)| {
        if pol && let Some(AtomKind::Action(_, aid)) = core.arena().kind(var) {
            Some(aid)
        } else {
            None
        }
    });

    Ok(Some(RolloutContext {
        exclusions,
        stale_budget_clauses,
        warm_start_hit,
        hint_action,
    }))
}

#[must_use]
pub fn cem_config_for_rollout(
    ctx: &RolloutContext,
    pending_mid_lit: Option<Lit>,
    horizon: usize,
    action_count: usize,
) -> CemConfig {
    let (mut samples, mut iterations) = match pending_mid_lit {
        Some(_) if ctx.warm_start_hit => (4usize, 2usize),
        Some(_) => (12usize, 4usize),
        None => (8usize, 3usize),
    };
    if ctx.stale_budget_clauses > 0 {
        samples = samples.saturating_add(4);
        iterations = iterations.max(4);
    }
    CemConfig {
        samples,
        horizon,
        iterations,
        elite_frac: 0.25,
        init_std: 0.42,
        r_ood: 3.0,
        goal_weight: 0.8,
        goal_bandwidth: 0.6,
        reward_weight: 0.15,
        action_count: action_count.max(1),
    }
}

pub fn find_or_alloc_query_cell(
    core: &mut SmctsCore,
    registry: &mut CellRegistry,
    z: &LatentVec,
    allow_unit_root: bool,
) -> (HyperCell, Lit) {
    for cell in registry.active_cells() {
        if cell.contains(z)
            && let Some(v) = core.arena().get(AtomKind::Cell(cell.id))
            && core.provenance().eval_lit(Lit::pos(v)).is_none()
        {
            return (*cell, Lit::pos(v));
        }
    }
    let id = registry.allocate_id();
    let (lo, hi) = if allow_unit_root && registry.allocated_count() <= 1 {
        ([0.0; 24], [1.0; 24])
    } else {
        point_box_around(z, 0.25)
    };
    let cell = HyperCell {
        id,
        lo,
        hi,
        depth: 0,
        split_dim: None,
    };
    let var = core.register_atom(AtomKind::Cell(id));
    let mut arena_copy = core.arena().clone();
    registry.register_cell(cell, &mut arena_copy);
    (cell, Lit::pos(var))
}

pub fn sync_cell_lit(core: &mut SmctsCore, id: CellId) -> Lit {
    Lit::pos(core.register_atom(AtomKind::Cell(id)))
}

#[must_use]
pub fn is_cell_blocked(
    config: AblationConfig,
    exclusions: &[ExclusionBox],
    q_cell: &HyperCell,
    z: &LatentVec,
) -> bool {
    q_cell.depth >= config.cegar_d_max()
        && exclusions.iter().any(|b| {
            b.lo.iter()
                .zip(b.hi.iter())
                .zip(z.iter())
                .all(|((&l, &h), &zv)| zv >= l && zv <= h)
        })
}

pub fn push_residual(residuals: &mut Vec<f32>, pred: &LatentVec, actual: &LatentVec) {
    residuals.push(l2_distance(pred, actual).min(0.5));
    if residuals.len() > 64 {
        residuals.remove(0);
    }
}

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
    handle_refutation_with_policy(
        core,
        registry,
        config,
        q_cell,
        stage,
        action_ids,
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
    let mut z_bad = *z_bad_raw;
    if l2_distance(&z_bad, z_good) < 1e-4 {
        z_bad[0] = (z_bad[0] + 0.35).clamp(0.0, 1.0);
    }

    let t_ref = Instant::now();
    let mut mid_lit_opt = None;
    let mut last_cut = None;
    let conflict_lits = if action_ids.len() >= 3 && config.backtrack_mode() != BacktrackMode::None {
        let first_v = core.register_atom(AtomKind::Action(stage, action_ids[0]));
        let mid_v = core.register_atom(AtomKind::Action(
            Stage(stage.0.saturating_add(1)),
            action_ids[1],
        ));
        mid_lit_opt = Some(Lit::pos(mid_v));
        let last_idx = action_ids.len().saturating_sub(1);
        let last_v = core.register_atom(AtomKind::Action(
            Stage(stage.0.saturating_add(last_idx as u16)),
            action_ids[last_idx],
        ));
        let c_lvl = core.provenance().get(last_v).map_or(0, |p| p.level.0);
        let j_lvl = core.provenance().get(first_v).map_or(0, |p| p.level.0);
        last_cut = Some(BackjumpArc {
            conflict_level: c_lvl,
            jump_level: j_lvl,
            asserting_lit: format!(
                "!A({},{})",
                stage.0 + last_idx as u16,
                action_ids[last_idx].0
            ),
            lbd: 2,
            chrono: config.backtrack_mode() == BacktrackMode::ChronoBt,
        });
        vec![Lit::neg(first_v), Lit::neg(last_v)]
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
        let outcome = classify_and_refine_with_policy(q_cell, wits, left_id, right_id, policy)
            .map_err(|e| format!("cegar refine error: {e}"))?;
        match outcome {
            CegarOutcome::SpuriousSplit {
                parent,
                left,
                right,
                ..
            } => {
                let _ = sync_cell_lit(core, left.id);
                let r_lit = sync_cell_lit(core, right.id);
                let mut arena_copy = core.arena().clone();
                let _ = registry.apply_split(parent, left, right, &mut arena_copy);
                let _ = core.step(Observation::RefinedCells {
                    parent_cell: parent,
                    child_cells: vec![left.id, right.id],
                    resolved: true,
                    refutation_lits: Some(vec![r_lit.negate()]),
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
                let _ = core.step(Observation::RefinedCells {
                    parent_cell: cell_id,
                    child_cells: Vec::new(),
                    resolved: true,
                    refutation_lits: Some(vec![c_lit.negate()]),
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
