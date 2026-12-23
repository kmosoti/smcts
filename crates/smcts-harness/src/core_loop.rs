use crate::config::AblationConfig;
use crate::features::{active_exclusions_from_clauses, point_box_around};
pub use crate::refute_loop::{
    handle_refutation, handle_refutation_at_step, handle_refutation_with_policy,
    record_budget_timeout,
};
use smcts_bridge::{CellRegistry, HyperCell};
use smcts_core::Directive;
use smcts_core::SmctsCore;
use smcts_core::provenance::AtomKind;
use smcts_core::types::{ActionId, CellId, Lit};
use smcts_jepa::embed::l2_distance;
use smcts_jepa::{CemConfig, ExclusionBox, LatentVec, point_in_exclusion_padded};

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
    _ctx: &RolloutContext,
    _pending_mid_lit: Option<Lit>,
    horizon: usize,
    action_count: usize,
) -> CemConfig {
    // Compute-matched rollout budget across all configs (no warm_start or stale multipliers).
    CemConfig {
        samples: 8,
        horizon,
        iterations: 3,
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
    find_or_alloc_query_cell_inner(core, registry, z, allow_unit_root, 0.04, false)
}

pub fn find_or_alloc_query_cell_with_radius(
    core: &mut SmctsCore,
    registry: &mut CellRegistry,
    z: &LatentVec,
    allow_unit_root: bool,
    neural_radius: f32,
) -> (HyperCell, Lit) {
    find_or_alloc_query_cell_inner(core, registry, z, allow_unit_root, neural_radius, true)
}

fn find_or_alloc_query_cell_inner(
    core: &mut SmctsCore,
    registry: &mut CellRegistry,
    z: &LatentVec,
    allow_unit_root: bool,
    neural_radius: f32,
    reuse_committed: bool,
) -> (HyperCell, Lit) {
    for cell in registry.active_cells() {
        if cell.contains(z)
            && let Some(v) = core.arena().get(AtomKind::Cell(cell.id))
            && let ev = core.provenance().eval_lit(Lit::pos(v))
            && (if reuse_committed {
                ev != Some(false)
            } else {
                ev.is_none()
            })
        {
            return (*cell, Lit::pos(v));
        }
    }
    let id = registry.allocate_id();
    let (lo, hi) = if allow_unit_root && registry.allocated_count() <= 1 {
        ([0.0; 24], [1.0; 24])
    } else if allow_unit_root {
        point_box_around(z, 0.25)
    } else {
        point_box_around(z, neural_radius.clamp(0.02, 0.20))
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
        && exclusions
            .iter()
            .any(|b| point_in_exclusion_padded(z, b, 0.0))
}

pub fn push_residual(residuals: &mut Vec<f32>, pred: &LatentVec, actual: &LatentVec) {
    residuals.push(l2_distance(pred, actual).min(0.5));
    if residuals.len() > 64 {
        residuals.remove(0);
    }
}
