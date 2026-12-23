use crate::schemas::CrafterSubgoal;
use smcts_bridge::{CellRegistry, ConformalCalibrator, HyperCell};
use smcts_core::SmctsCore;
use smcts_core::provenance::AtomKind;
use smcts_jepa::{
    CrafterFeatures, ExclusionBox, LATENT_DIM, LatentVec, ZendoFeatures, encode_crafter,
    encode_zendo,
};
use smcts_verifier::{
    CrafterSnapshot, CrafterTask, Piece, Tile, ZColor, ZOrientation, ZShape, ZSize, ZendoRule,
    ZendoRuleFamily, ZendoSnapshot,
};

fn delta_dist(delta: Option<(i8, i8)>, fallback: f32) -> (f32, f32, f32) {
    match delta {
        Some((dx, dy)) => {
            let fx = f32::from(dx);
            let fy = f32::from(dy);
            (fx, fy, fx.abs() + fy.abs())
        }
        None => (0.0, 0.0, fallback),
    }
}

#[must_use]
pub fn crafter_snapshot_to_features(snap: &CrafterSnapshot) -> CrafterFeatures {
    let (fx, fy) = snap.facing.delta();
    let (tx, ty, td) = delta_dist(snap.nearest_tree, 12.0);
    let (sx, sy, sd) = delta_dist(snap.nearest_stone, 12.0);
    let (ix, iy, id) = delta_dist(snap.nearest_iron, 16.0);
    let (hx, hy, hd) = delta_dist(snap.nearest_hazard, 14.0);

    let passable = snap.local_patch.iter().filter(|t| t.is_walkable()).count() as f32 / 25.0;
    let resources = snap
        .local_patch
        .iter()
        .filter(|t| matches!(t, Tile::Tree | Tile::Stone | Tile::Coal | Tile::Iron))
        .count() as f32
        / 25.0;
    let sword_tier = if snap.inventory.iron_sword > 0 {
        3
    } else if snap.inventory.stone_sword > 0 {
        2
    } else if snap.inventory.wood_sword > 0 {
        1
    } else {
        0
    };

    CrafterFeatures {
        pos_x: f32::from(snap.player_x),
        pos_y: f32::from(snap.player_y),
        width: f32::from(snap.width),
        height: f32::from(snap.height),
        facing_dx: f32::from(fx),
        facing_dy: f32::from(fy),
        health: f32::from(snap.vitals.health),
        max_health: 9.0,
        energy: f32::from(snap.vitals.energy),
        max_energy: 9.0,
        wood: f32::from(snap.inventory.wood),
        stone: f32::from(snap.inventory.stone),
        coal: f32::from(snap.inventory.coal),
        iron: f32::from(snap.inventory.iron),
        has_table: snap.tables_placed > 0 || snap.nearest_table.is_some(),
        has_furnace: snap.furnaces_placed > 0 || snap.nearest_furnace.is_some(),
        wood_pickaxe: snap.inventory.wood_pickaxe > 0,
        stone_pickaxe: snap.inventory.stone_pickaxe > 0,
        iron_pickaxe: snap.inventory.iron_pickaxe > 0,
        sword_tier,
        nearest_tree_dx: tx,
        nearest_tree_dy: ty,
        nearest_tree_dist: td,
        nearest_stone_dx: sx,
        nearest_stone_dy: sy,
        nearest_stone_dist: sd,
        nearest_iron_dx: ix,
        nearest_iron_dy: iy,
        nearest_iron_dist: id,
        nearest_hazard_dx: hx,
        nearest_hazard_dy: hy,
        nearest_hazard_dist: hd,
        local_passable_ratio: passable,
        local_resource_density: resources,
        step_progress: f32::from(snap.step) / f32::from(snap.max_steps.max(1)),
        goal_tier_progress: f32::from(snap.task_progress_pct) / 100.0,
    }
}

#[must_use]
pub fn crafter_goal_anchor(snap: &CrafterSnapshot) -> LatentVec {
    let mut feat = crafter_snapshot_to_features(snap);
    feat.goal_tier_progress = 1.0;
    feat.step_progress = (feat.step_progress + 0.15).min(1.0);
    match snap.task {
        CrafterTask::GatherWood => {
            feat.wood = feat.wood.max(2.0);
        }
        CrafterTask::WoodTable => {
            feat.wood = feat.wood.max(2.0);
            feat.has_table = true;
        }
        CrafterTask::WoodPickaxe => {
            feat.has_table = true;
            feat.wood_pickaxe = true;
        }
        CrafterTask::StonePickaxe => {
            feat.has_table = true;
            feat.wood_pickaxe = true;
            feat.stone_pickaxe = true;
        }
        CrafterTask::IronPickaxe => {
            feat.has_table = true;
            feat.has_furnace = true;
            feat.wood_pickaxe = true;
            feat.stone_pickaxe = true;
            feat.iron_pickaxe = true;
        }
        CrafterTask::SurvivalHazard => {
            feat.has_table = true;
            feat.sword_tier = feat.sword_tier.max(1);
        }
    }
    encode_crafter(&feat)
}

/// Clamps only the active symbolic `R+` subgoal target features with zero BFS moves.
#[must_use]
pub fn crafter_subgoal_anchor(snap: &CrafterSnapshot, subgoal: CrafterSubgoal) -> LatentVec {
    let mut feat = crafter_snapshot_to_features(snap);
    match subgoal {
        CrafterSubgoal::GatherWood(_) => {
            let d = feat.nearest_tree_dist.max(1.0);
            feat.nearest_tree_dx /= d;
            feat.nearest_tree_dy /= d;
            feat.nearest_tree_dist = 1.0;
            feat.wood += 1.0;
        }
        CrafterSubgoal::PlaceTable => {
            feat.has_table = true;
            feat.wood = (feat.wood - 2.0).max(0.0);
        }
        CrafterSubgoal::CraftWoodPickaxe => feat.wood_pickaxe = true,
        CrafterSubgoal::GatherStone(_) => {
            let d = feat.nearest_stone_dist.max(1.0);
            feat.nearest_stone_dx /= d;
            feat.nearest_stone_dy /= d;
            feat.nearest_stone_dist = 1.0;
            feat.stone += 1.0;
        }
        CrafterSubgoal::CraftStonePickaxe => feat.stone_pickaxe = true,
        CrafterSubgoal::GatherCoal(_) => feat.coal += 1.0,
        CrafterSubgoal::GatherIron(_) => {
            let d = feat.nearest_iron_dist.max(1.0);
            feat.nearest_iron_dx /= d;
            feat.nearest_iron_dy /= d;
            feat.nearest_iron_dist = 1.0;
            feat.iron += 1.0;
        }
        CrafterSubgoal::PlaceFurnace => feat.has_furnace = true,
        CrafterSubgoal::CraftIronPickaxe => feat.iron_pickaxe = true,
        CrafterSubgoal::CraftWoodSword => feat.sword_tier = feat.sword_tier.max(1),
        CrafterSubgoal::DefeatZombie => {
            let d = feat.nearest_hazard_dist.max(1.0);
            feat.nearest_hazard_dx /= d;
            feat.nearest_hazard_dy /= d;
            feat.nearest_hazard_dist = 1.0;
            feat.goal_tier_progress = 1.0;
        }
    }
    encode_crafter(&feat)
}

#[must_use]
pub fn zendo_snapshot_to_features(snap: &ZendoSnapshot, consistent: &[ZendoRule]) -> ZendoFeatures {
    let latest = snap.history.last();
    let pieces: &[Piece] = latest.map_or(&[], |k| k.koan.pieces.as_slice());
    let n = pieces.len().max(1) as f32;

    let mut color_dist = [0.0f32; 3];
    let mut size_dist = [0.0f32; 3];
    let mut shape_dist = [0.0f32; 3];
    let mut orientation_dist = [0.0f32; 3];
    let mut grounded = 0usize;

    for p in pieces {
        color_dist[match p.color {
            ZColor::Red => 0,
            ZColor::Blue => 1,
            ZColor::Yellow => 2,
        }] += 1.0 / n;
        size_dist[match p.size {
            ZSize::Small => 0,
            ZSize::Medium => 1,
            ZSize::Large => 2,
        }] += 1.0 / n;
        shape_dist[match p.shape {
            ZShape::Pyramid => 0,
            ZShape::Block => 1,
            ZShape::Wedge => 2,
        }] += 1.0 / n;
        orientation_dist[match p.orientation {
            ZOrientation::Upright => 0,
            ZOrientation::Flat => 1,
            ZOrientation::Tilted => 2,
        }] += 1.0 / n;
        if p.grounded {
            grounded += 1;
        }
    }

    let mut fam_counts = [0usize; 4];
    for r in consistent {
        let idx = match r.family() {
            ZendoRuleFamily::SingleFeature => 0,
            ZendoRuleFamily::Conjunctive => 1,
            ZendoRuleFamily::RelationalCount => 2,
            ZendoRuleFamily::ParityAndColor => 3,
        };
        fam_counts[idx] += 1;
    }
    let total_c = consistent.len().max(1) as f32;
    let rule_hypothesis_scores = [
        fam_counts[0] as f32 / total_c,
        fam_counts[1] as f32 / total_c,
        fam_counts[2] as f32 / total_c,
        fam_counts[3] as f32 / total_c,
    ];
    let entropy = ((consistent.len().max(1) as f32).ln() / 66.0f32.ln()).clamp(0.0, 1.0);
    let margin = if consistent.len() <= 1 {
        1.0
    } else {
        1.0 / (consistent.len() as f32).sqrt()
    };

    ZendoFeatures {
        piece_count: pieces.len() as f32,
        color_dist,
        size_dist,
        shape_dist,
        orientation_dist,
        grounded_ratio: grounded as f32 / n,
        relational_cooccurrence: (snap.positive_count as f32) / (snap.history.len().max(1) as f32),
        same_color_pair_ratio: color_dist.iter().copied().fold(0.0, f32::max),
        size_monotonicity: 0.5,
        parity_ratio: (grounded % 2) as f32,
        rule_hypothesis_scores,
        hypothesis_entropy: entropy,
        counterexample_margin: margin,
        step_progress: f32::from(snap.step) / f32::from(snap.max_steps.max(1)),
    }
}

#[must_use]
pub fn zendo_goal_anchor(snap: &ZendoSnapshot, consistent: &[ZendoRule]) -> LatentVec {
    let mut feat = zendo_snapshot_to_features(snap, consistent);
    feat.hypothesis_entropy = 0.0;
    feat.counterexample_margin = 1.0;
    feat.step_progress = 1.0;
    let fam_idx = match snap.family {
        ZendoRuleFamily::SingleFeature => 0,
        ZendoRuleFamily::Conjunctive => 1,
        ZendoRuleFamily::RelationalCount => 2,
        ZendoRuleFamily::ParityAndColor => 3,
    };
    feat.rule_hypothesis_scores = [0.0; 4];
    feat.rule_hypothesis_scores[fam_idx] = 1.0;
    encode_zendo(&feat)
}

#[must_use]
pub fn calibrate_conformal(residuals: &[f32], horizon: usize, enabled: bool) -> f32 {
    if !enabled {
        return 0.0;
    }
    let sample = if residuals.is_empty() {
        &[0.03f32, 0.05, 0.08, 0.12][..]
    } else {
        residuals
    };
    ConformalCalibrator::calibrate(sample, 0.1, horizon.max(1))
        .map_or(0.05, |c| c.quantile.clamp(0.01, 0.25))
}

#[must_use]
pub fn cell_to_exclusion_box(cell: &HyperCell, conformal_margin: f32) -> ExclusionBox {
    ExclusionBox::new(cell.lo, cell.hi, conformal_margin)
}

#[must_use]
pub fn point_box_around(z: &LatentVec, half_width: f32) -> ([f32; LATENT_DIM], [f32; LATENT_DIM]) {
    let mut lo = [0.0f32; LATENT_DIM];
    let mut hi = [1.0f32; LATENT_DIM];
    for d in 0..LATENT_DIM {
        lo[d] = (z[d] - half_width).clamp(0.0, 1.0);
        hi[d] = (z[d] + half_width).clamp(0.0, 1.0);
        if lo[d] > hi[d] {
            lo[d] = hi[d];
        }
    }
    (lo, hi)
}

#[must_use]
pub fn active_exclusions_from_clauses(
    core: &SmctsCore,
    clauses: &[smcts_core::types::Clause],
    registry: &CellRegistry,
    conformal_margin: f32,
) -> Vec<ExclusionBox> {
    let mut boxes = Vec::new();
    let mut seen_cells = std::collections::BTreeSet::new();
    for only_proved in [true, false] {
        for c in clauses {
            if c.exactness.is_proved() != only_proved {
                continue;
            }
            for &lit in &c.lits {
                if lit.is_neg()
                    && let Some(AtomKind::Cell(cid)) = core.arena().kind(lit.var())
                    && seen_cells.insert(cid)
                    && let Some(cell) = registry.get(cid)
                {
                    boxes.push(cell_to_exclusion_box(cell, conformal_margin));
                    if boxes.len() >= 6 {
                        return boxes;
                    }
                }
            }
        }
    }
    boxes
}

#[must_use]
pub fn active_exclusions_from_core(
    core: &SmctsCore,
    registry: &CellRegistry,
    conformal_margin: f32,
) -> Vec<ExclusionBox> {
    let mut all: Vec<smcts_core::types::Clause> = core.neg_core().clauses().to_vec();
    all.extend(core.neg_cache().iter().map(|(_, c)| c.clone()));
    active_exclusions_from_clauses(core, &all, registry, conformal_margin)
}
