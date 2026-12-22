use crate::embed::{LatentVec, l2_distance_sq};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ExclusionBox {
    pub lo: LatentVec,
    pub hi: LatentVec,
    pub conformal_margin: f32,
}

impl ExclusionBox {
    pub fn new(lo: LatentVec, hi: LatentVec, conformal_margin: f32) -> Self {
        Self {
            lo,
            hi,
            conformal_margin,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EnergyConfig {
    pub manifold_weight: f32,
    pub repulse_weight: f32,
    pub bandwidth: f32,
    pub conformal_radius: f32,
    pub grounded: bool,
}

impl EnergyConfig {
    pub fn grounded_default() -> Self {
        Self {
            manifold_weight: 2.0,
            repulse_weight: 4.0,
            bandwidth: 0.35,
            conformal_radius: 0.05,
            grounded: true,
        }
    }

    pub fn ungrounded_default() -> Self {
        Self {
            manifold_weight: 0.0,
            repulse_weight: 4.0,
            bandwidth: 0.35,
            conformal_radius: 0.0,
            grounded: false,
        }
    }
}

pub fn dist_box_padded(z: &LatentVec, box_c: &ExclusionBox, conformal_radius: f32) -> f32 {
    let margin = if box_c.conformal_margin.is_finite() {
        box_c.conformal_margin.max(0.0)
    } else {
        0.0
    };
    let radius = if conformal_radius.is_finite() {
        conformal_radius.max(0.0)
    } else {
        0.0
    };
    let pad = margin.max(radius);
    let mut sq_sum = 0.0f32;
    for ((&zi, &lo), &hi) in z.iter().zip(box_c.lo.iter()).zip(box_c.hi.iter()) {
        let lo_p = lo.min(hi) - pad;
        let hi_p = lo.max(hi) + pad;
        let d = if zi < lo_p {
            lo_p - zi
        } else if zi > hi_p {
            zi - hi_p
        } else {
            0.0
        };
        sq_sum += d * d;
    }
    sq_sum.sqrt()
}

pub fn evaluate_energy(
    z: &LatentVec,
    mu_prior: &LatentVec,
    goal_anchor: Option<&LatentVec>,
    exclusions: &[ExclusionBox],
    config: &EnergyConfig,
) -> f32 {
    evaluate_energy_with_goal(z, mu_prior, goal_anchor, 1.0, 0.6, exclusions, config)
}

pub fn evaluate_energy_with_goal(
    z: &LatentVec,
    mu_prior: &LatentVec,
    goal_anchor: Option<&LatentVec>,
    goal_weight: f32,
    goal_bandwidth: f32,
    exclusions: &[ExclusionBox],
    config: &EnergyConfig,
) -> f32 {
    let e_goal = match goal_anchor {
        Some(anchor) if goal_weight > 0.0 => {
            let bw_g = goal_bandwidth.max(1e-3);
            let d2 = l2_distance_sq(z, anchor);
            -goal_weight * (-d2 / (2.0 * bw_g * bw_g)).exp()
        }
        _ => 0.0,
    };

    let repulse_w = config.repulse_weight.max(0.0);
    if config.grounded {
        let prior = 0.5 * config.manifold_weight.max(0.0) * l2_distance_sq(z, mu_prior);
        let bw = config.bandwidth.max(1e-3);
        let denom = 2.0 * bw * bw;
        let repulse: f32 = exclusions
            .iter()
            .map(|b| {
                let d = dist_box_padded(z, b, config.conformal_radius);
                repulse_w * (-(d * d) / denom).exp()
            })
            .sum();
        prior + repulse + e_goal
    } else {
        // D1 ungrounded mode: manifold_weight = 0.0, conformal_radius = 0.0,
        // unanchored 1 / (dist + 1e-3) barrier where exp(-E(z)) is non-integrable.
        let repulse: f32 = exclusions
            .iter()
            .map(|b| {
                let raw = ExclusionBox {
                    lo: b.lo,
                    hi: b.hi,
                    conformal_margin: 0.0,
                };
                let d = dist_box_padded(z, &raw, 0.0);
                repulse_w / (d + 1e-3)
            })
            .sum();
        repulse + e_goal
    }
}

#[must_use]
pub fn point_in_exclusion_padded(
    z: &LatentVec,
    box_c: &ExclusionBox,
    conformal_radius: f32,
) -> bool {
    dist_box_padded(z, box_c, conformal_radius) <= 0.0
}

#[must_use]
pub fn blend_prior_anchor(
    global_mu: &LatentVec,
    subgoal_anchor: Option<&LatentVec>,
    local_blend: f32,
) -> LatentVec {
    let w = if local_blend.is_finite() {
        local_blend.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let Some(anchor) = subgoal_anchor else {
        return *global_mu;
    };
    let mut out = [0.0f32; crate::embed::LATENT_DIM];
    for ((dst, &g), &a) in out.iter_mut().zip(global_mu.iter()).zip(anchor.iter()) {
        *dst = g * (1.0 - w) + a * w;
    }
    out
}
