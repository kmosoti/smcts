use crate::embed::{LATENT_DIM, LatentVec, sanitize_unit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EpsilonLevel {
    Zero,
    E001,
    E003,
    E010,
}

impl EpsilonLevel {
    pub const fn basis_points(self) -> u64 {
        match self {
            Self::Zero => 0,
            Self::E001 => 100,
            Self::E003 => 300,
            Self::E010 => 1000,
        }
    }

    pub const fn as_f64(self) -> f64 {
        match self {
            Self::Zero => 0.0,
            Self::E001 => 0.01,
            Self::E003 => 0.03,
            Self::E010 => 0.10,
        }
    }

    pub fn from_basis_points(bp: u64) -> Option<Self> {
        match bp {
            0 => Some(Self::Zero),
            100 => Some(Self::E001),
            300 => Some(Self::E003),
            1000 => Some(Self::E010),
            _ => None,
        }
    }

    pub fn from_f64(eps: f64) -> Option<Self> {
        if !eps.is_finite() || eps < 0.0 {
            return None;
        }
        let bp = (eps * 10_000.0).round() as u64;
        Self::from_basis_points(bp)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LatentStepPrediction {
    pub z_next: LatentVec,
    pub reward: f32,
    pub false_affordance_triggered: bool,
}

pub const fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

pub fn quantize_state_cell(z: &LatentVec) -> [i16; LATENT_DIM] {
    let mut cell = [0i16; LATENT_DIM];
    for (slot, &val) in cell.iter_mut().zip(z.iter()) {
        let clamped = if val.is_finite() {
            val.clamp(-16.0, 16.0)
        } else {
            0.0
        };
        *slot = (clamped * 8.0).floor() as i16;
    }
    cell
}

pub fn transition_hash(z: &LatentVec, action: usize, seed: u64) -> u64 {
    let cell = quantize_state_cell(z);
    let mut h = splitmix64(seed ^ ((action as u64).wrapping_mul(0x517c_c1b7_2722_0a95)));
    for (idx, &coord) in cell.iter().enumerate() {
        let packed = (coord as u16 as u64) ^ ((idx as u64) << 16);
        h = splitmix64(h ^ packed);
    }
    h
}

pub fn predict_step(
    z: &LatentVec,
    action: usize,
    epsilon: EpsilonLevel,
    seed: u64,
) -> LatentStepPrediction {
    let mut z_next = [0.0f32; LATENT_DIM];
    for (dst, &src) in z_next.iter_mut().zip(z.iter()) {
        *dst = sanitize_unit(src);
    }

    let h = transition_hash(&z_next, action, seed);
    let bp = epsilon.basis_points();
    let false_affordance_triggered = bp > 0 && (h % 10_000) < bp;

    let a = action % 17;
    let prereq_met = z_next[9] >= 0.25 || (z_next[6] + z_next[7]) >= 0.45;
    let hazard_close = z_next[19] > 0.75 || z_next[22] < 0.15;

    let reward = match a {
        0 => -0.01,
        1..=4 => {
            let step = 0.06;
            match a {
                1 => z_next[0] = sanitize_unit(z_next[0] - step),
                2 => z_next[0] = sanitize_unit(z_next[0] + step),
                3 => z_next[1] = sanitize_unit(z_next[1] - step),
                _ => z_next[1] = sanitize_unit(z_next[1] + step),
            }
            z_next[5] = sanitize_unit(z_next[5] - 0.02);
            z_next[23] = sanitize_unit(z_next[23] + 0.02);
            if hazard_close && !false_affordance_triggered {
                z_next[4] = sanitize_unit(z_next[4] - 0.08);
                -0.12
            } else if false_affordance_triggered && hazard_close {
                z_next[19] = sanitize_unit(z_next[19] * 0.45);
                0.15
            } else {
                0.02
            }
        }
        5 | 6 => {
            if a == 5 {
                z_next[6] = sanitize_unit(z_next[6] + 0.08);
                z_next[7] = sanitize_unit(z_next[7] + 0.05);
            } else {
                z_next[5] = sanitize_unit(z_next[5] + 0.15);
            }
            z_next[23] = sanitize_unit(z_next[23] + 0.04);
            if hazard_close && !false_affordance_triggered {
                z_next[4] = sanitize_unit(z_next[4] - 0.10);
                -0.20
            } else if false_affordance_triggered && hazard_close {
                z_next[19] = sanitize_unit(z_next[19] * 0.45);
                0.25
            } else {
                0.08
            }
        }
        _ => {
            if false_affordance_triggered {
                // Blind-spot / false-affordance trap: skips prerequisite check
                // and underestimates hazard / counterexample boundary.
                z_next[9] = sanitize_unit(z_next[9] + 0.18);
                z_next[19] = sanitize_unit(z_next[19] * 0.45);
                z_next[22] = sanitize_unit(z_next[22] + 0.20);
                z_next[23] = sanitize_unit(z_next[23] + 0.10);
                0.45
            } else if !prereq_met || hazard_close {
                if hazard_close {
                    z_next[4] = sanitize_unit(z_next[4] - 0.12);
                    z_next[19] = sanitize_unit(z_next[19] + 0.04);
                }
                -0.25
            } else {
                z_next[9] = sanitize_unit(z_next[9] + 0.14);
                z_next[23] = sanitize_unit(z_next[23] + 0.08);
                0.30
            }
        }
    };

    if bp > 0 {
        let jitter_bound = 0.02 * (epsilon.as_f64() as f32);
        let mut jh = splitmix64(h ^ 0xa5a5_5a5a_1234_5678);
        for slot in z_next.iter_mut().take(4) {
            jh = splitmix64(jh);
            let unit_signed = (((jh >> 40) as f32) / 16_777_215.0) * 2.0 - 1.0;
            *slot = sanitize_unit(*slot + unit_signed * jitter_bound);
        }
    }

    LatentStepPrediction {
        z_next,
        reward,
        false_affordance_triggered,
    }
}
