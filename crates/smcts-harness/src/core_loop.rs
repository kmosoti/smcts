use crate::config::AblationConfig;
use crate::features::point_box_around;
use smcts_bridge::{CegarOutcome, CellRegistry, HyperCell, classify_and_refine};
use smcts_core::SmctsCore;
use smcts_core::provenance::AtomKind;
use smcts_core::types::{CellId, Exactness, Lit, Stage};
use smcts_core::{BacktrackMode, Directive, Mode, Observation, RMinusMode};
use smcts_jepa::embed::l2_distance;
use smcts_jepa::{ExclusionBox, LatentVec};
use std::time::Instant;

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
pub fn is_cell_blocked(config: AblationConfig, exclusions: &[ExclusionBox], z: &LatentVec) -> bool {
    !exclusions.is_empty()
        && config.cegar_d_max() == 0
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
    action_ids: &[smcts_core::types::ActionId],
    z_good: &LatentVec,
    z_bad_raw: &LatentVec,
    prev_clamped: &mut usize,
    need_reground: &mut bool,
    symbolic_ns: &mut u64,
) -> Result<(), String> {
    let mut z_bad = *z_bad_raw;
    if l2_distance(&z_bad, z_good) < 1e-4 {
        z_bad[0] = (z_bad[0] + 0.35).clamp(0.0, 1.0);
    }

    let t_ref = Instant::now();
    let mut mid_lit_opt = None;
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
        vec![Lit::neg(first_v), Lit::neg(last_v)]
    } else {
        vec![sync_cell_lit(core, q_cell.id).negate()]
    };

    let ref_dir = core
        .step(Observation::Refuted {
            conflict_lits,
            cell_id: Some(q_cell.id),
            exactness: Exactness::Proved,
            spurious_candidate: true,
        })
        .map_err(|e| format!("core refute error: {e}"))?;

    if let Some(mid_lit) = mid_lit_opt {
        *prev_clamped = usize::from(core.provenance().eval_lit(mid_lit) == Some(true));
        *need_reground = core.provenance().eval_lit(mid_lit).is_none();
    }

    if let Directive::RequestRefine { cell_id, .. } = ref_dir {
        let left_id = registry.allocate_id();
        let right_id = registry.allocate_id();
        let outcome = classify_and_refine(
            q_cell,
            &[(*z_good, true), (z_bad, false)],
            left_id,
            right_id,
        )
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
                let _ = core.step(Observation::RefinedCells {
                    parent_cell: cell_id,
                    child_cells: Vec::new(),
                    resolved: true,
                    refutation_lits: Some(vec![c_lit.negate()]),
                    exactness,
                });
            }
        }
    }
    *symbolic_ns += t_ref.elapsed().as_nanos() as u64;
    Ok(())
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
