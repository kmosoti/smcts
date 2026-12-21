use serde::{Deserialize, Serialize};

pub const LATENT_DIM: usize = 24;

pub type LatentVec = [f32; LATENT_DIM];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrafterFeatures {
    pub pos_x: f32,
    pub pos_y: f32,
    pub width: f32,
    pub height: f32,
    pub facing_dx: f32,
    pub facing_dy: f32,
    pub health: f32,
    pub max_health: f32,
    pub energy: f32,
    pub max_energy: f32,
    pub wood: f32,
    pub stone: f32,
    pub coal: f32,
    pub iron: f32,
    pub has_table: bool,
    pub has_furnace: bool,
    pub wood_pickaxe: bool,
    pub stone_pickaxe: bool,
    pub iron_pickaxe: bool,
    pub sword_tier: u8,
    pub nearest_tree_dx: f32,
    pub nearest_tree_dy: f32,
    pub nearest_tree_dist: f32,
    pub nearest_stone_dx: f32,
    pub nearest_stone_dy: f32,
    pub nearest_stone_dist: f32,
    pub nearest_iron_dx: f32,
    pub nearest_iron_dy: f32,
    pub nearest_iron_dist: f32,
    pub nearest_hazard_dx: f32,
    pub nearest_hazard_dy: f32,
    pub nearest_hazard_dist: f32,
    pub local_passable_ratio: f32,
    pub local_resource_density: f32,
    pub step_progress: f32,
    pub goal_tier_progress: f32,
}

impl Default for CrafterFeatures {
    fn default() -> Self {
        Self {
            pos_x: 8.0,
            pos_y: 8.0,
            width: 16.0,
            height: 16.0,
            facing_dx: 0.0,
            facing_dy: 1.0,
            health: 9.0,
            max_health: 9.0,
            energy: 9.0,
            max_energy: 9.0,
            wood: 0.0,
            stone: 0.0,
            coal: 0.0,
            iron: 0.0,
            has_table: false,
            has_furnace: false,
            wood_pickaxe: false,
            stone_pickaxe: false,
            iron_pickaxe: false,
            sword_tier: 0,
            nearest_tree_dx: 0.0,
            nearest_tree_dy: 0.0,
            nearest_tree_dist: 8.0,
            nearest_stone_dx: 0.0,
            nearest_stone_dy: 0.0,
            nearest_stone_dist: 8.0,
            nearest_iron_dx: 0.0,
            nearest_iron_dy: 0.0,
            nearest_iron_dist: 12.0,
            nearest_hazard_dx: 0.0,
            nearest_hazard_dy: 0.0,
            nearest_hazard_dist: 12.0,
            local_passable_ratio: 1.0,
            local_resource_density: 0.0,
            step_progress: 0.0,
            goal_tier_progress: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZendoFeatures {
    pub piece_count: f32,
    pub color_dist: [f32; 3],
    pub size_dist: [f32; 3],
    pub shape_dist: [f32; 3],
    pub orientation_dist: [f32; 3],
    pub grounded_ratio: f32,
    pub relational_cooccurrence: f32,
    pub same_color_pair_ratio: f32,
    pub size_monotonicity: f32,
    pub parity_ratio: f32,
    pub rule_hypothesis_scores: [f32; 4],
    pub hypothesis_entropy: f32,
    pub counterexample_margin: f32,
    pub step_progress: f32,
}

impl Default for ZendoFeatures {
    fn default() -> Self {
        Self {
            piece_count: 2.0,
            color_dist: [0.34, 0.33, 0.33],
            size_dist: [0.34, 0.33, 0.33],
            shape_dist: [0.34, 0.33, 0.33],
            orientation_dist: [0.34, 0.33, 0.33],
            grounded_ratio: 0.5,
            relational_cooccurrence: 0.5,
            same_color_pair_ratio: 0.33,
            size_monotonicity: 0.5,
            parity_ratio: 0.5,
            rule_hypothesis_scores: [0.25; 4],
            hypothesis_entropy: 1.0,
            counterexample_margin: 0.5,
            step_progress: 0.0,
        }
    }
}

#[inline]
pub fn sanitize_unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[inline]
fn sanitize_signed(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

#[inline]
fn saturate(x: f32, half_scale: f32) -> f32 {
    let v = if x.is_finite() { x.max(0.0) } else { 0.0 };
    sanitize_unit(v / (v + half_scale.max(1e-3)))
}

#[inline]
fn proximity(dist: f32) -> f32 {
    let d = if dist.is_finite() {
        dist.max(0.0)
    } else {
        1.0e6
    };
    sanitize_unit(1.0 / (1.0 + d))
}

#[inline]
fn dir_unit(delta: f32, dist: f32) -> f32 {
    let d = if dist.is_finite() { dist.abs() } else { 0.0 };
    let del = if delta.is_finite() { delta } else { 0.0 };
    sanitize_unit(0.5 + 0.5 * sanitize_signed(del / (1.0 + d)))
}

#[inline]
fn bool_f(flag: bool) -> f32 {
    if flag { 1.0 } else { 0.0 }
}

pub fn encode_crafter(f: &CrafterFeatures) -> LatentVec {
    let w = if f.width.is_finite() {
        f.width.max(1.0)
    } else {
        16.0
    };
    let h = if f.height.is_finite() {
        f.height.max(1.0)
    } else {
        16.0
    };
    let mh = if f.max_health.is_finite() {
        f.max_health.max(1.0)
    } else {
        9.0
    };
    let me = if f.max_energy.is_finite() {
        f.max_energy.max(1.0)
    } else {
        9.0
    };
    let tech = 0.15 * bool_f(f.has_table)
        + 0.15 * bool_f(f.has_furnace)
        + 0.15 * bool_f(f.wood_pickaxe)
        + 0.20 * bool_f(f.stone_pickaxe)
        + 0.20 * bool_f(f.iron_pickaxe)
        + 0.15 * (f32::from(f.sword_tier.min(3)) / 3.0);
    let hd = if f.nearest_hazard_dist.is_finite() {
        f.nearest_hazard_dist.abs()
    } else {
        0.0
    };
    let hdx = sanitize_signed(f.nearest_hazard_dx / (1.0 + hd));
    let hdy = sanitize_signed(f.nearest_hazard_dy / (1.0 + hd));

    [
        sanitize_unit(f.pos_x / w),
        sanitize_unit(f.pos_y / h),
        sanitize_unit(0.5 + 0.5 * sanitize_signed(f.facing_dx)),
        sanitize_unit(0.5 + 0.5 * sanitize_signed(f.facing_dy)),
        sanitize_unit(f.health / mh),
        sanitize_unit(f.energy / me),
        saturate(f.wood, 4.0),
        saturate(f.stone, 4.0),
        saturate(f.coal + 1.5 * f.iron, 4.0),
        sanitize_unit(tech),
        dir_unit(f.nearest_tree_dx, f.nearest_tree_dist),
        dir_unit(f.nearest_tree_dy, f.nearest_tree_dist),
        proximity(f.nearest_tree_dist),
        dir_unit(f.nearest_stone_dx, f.nearest_stone_dist),
        dir_unit(f.nearest_stone_dy, f.nearest_stone_dist),
        proximity(f.nearest_stone_dist),
        dir_unit(f.nearest_iron_dx, f.nearest_iron_dist),
        dir_unit(f.nearest_iron_dy, f.nearest_iron_dist),
        proximity(f.nearest_iron_dist),
        proximity(f.nearest_hazard_dist),
        sanitize_unit(0.5 + 0.25 * hdx + 0.25 * hdy),
        sanitize_unit(f.local_passable_ratio),
        sanitize_unit(f.local_resource_density),
        sanitize_unit(
            0.5 * sanitize_unit(f.step_progress) + 0.5 * sanitize_unit(f.goal_tier_progress),
        ),
    ]
}

pub fn encode_zendo(f: &ZendoFeatures) -> LatentVec {
    [
        sanitize_unit(f.piece_count / 4.0),
        sanitize_unit(f.color_dist[0]),
        sanitize_unit(f.color_dist[1]),
        sanitize_unit(f.color_dist[2]),
        sanitize_unit(f.size_dist[0]),
        sanitize_unit(f.size_dist[1]),
        sanitize_unit(f.size_dist[2]),
        sanitize_unit(f.shape_dist[0]),
        sanitize_unit(f.shape_dist[1]),
        sanitize_unit(f.shape_dist[2]),
        sanitize_unit(f.orientation_dist[0]),
        sanitize_unit(f.orientation_dist[1]),
        sanitize_unit(f.orientation_dist[2]),
        sanitize_unit(f.grounded_ratio),
        sanitize_unit(f.relational_cooccurrence),
        sanitize_unit(f.same_color_pair_ratio),
        sanitize_unit(f.size_monotonicity),
        sanitize_unit(f.parity_ratio),
        sanitize_unit(f.rule_hypothesis_scores[0]),
        sanitize_unit(f.rule_hypothesis_scores[1]),
        sanitize_unit(f.rule_hypothesis_scores[2]),
        sanitize_unit(f.rule_hypothesis_scores[3]),
        sanitize_unit(
            0.6 * sanitize_unit(f.counterexample_margin)
                + 0.4 * sanitize_unit(f.hypothesis_entropy),
        ),
        sanitize_unit(f.step_progress),
    ]
}

pub fn l2_distance_sq(a: &LatentVec, b: &LatentVec) -> f32 {
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| {
            let d = x - y;
            d * d
        })
        .sum()
}

pub fn l2_distance(a: &LatentVec, b: &LatentVec) -> f32 {
    l2_distance_sq(a, b).sqrt()
}
