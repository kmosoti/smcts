use crate::checkpoint::{
    DenseWeights, JepaCheckpoint, NEURAL_CKPT_SCHEMA, NeuralArchConfig, NormWeights,
    SigRegNormStats, fit_orthogonal_projector,
};
use crate::world_model::splitmix64;
use serde::{Deserialize, Serialize};

pub const NUM_DOMAINS: usize = 2;
pub const DOMAIN_CRAFTER: u8 = 0;
pub const DOMAIN_ZENDO: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoreMode {
    #[default]
    Isolated,
    Modulated,
}

impl CoreMode {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "isolated" | "" => Some(Self::Isolated),
            "modulated" | "film" | "swiglu" => Some(Self::Modulated),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Isolated => "isolated",
            Self::Modulated => "modulated",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DomainFilter {
    #[default]
    All,
    Crafter,
    Zendo,
}

impl DomainFilter {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "all" | "" => Some(Self::All),
            "crafter" => Some(Self::Crafter),
            "zendo" => Some(Self::Zendo),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Crafter => "crafter",
            Self::Zendo => "zendo",
        }
    }

    #[must_use]
    pub const fn matches(self, domain_id: u8) -> bool {
        match self {
            Self::All => true,
            Self::Crafter => domain_id == DOMAIN_CRAFTER,
            Self::Zendo => domain_id == DOMAIN_ZENDO,
        }
    }
}

#[must_use]
pub fn compute_progress_weight(reward: f32, delta_progress: f32, boost: f32) -> f32 {
    if !boost.is_finite() || boost <= 0.0 {
        return 1.0;
    }
    let rew = if reward.is_finite() {
        reward.abs()
    } else {
        0.0
    };
    let dprog = if delta_progress.is_finite() {
        delta_progress.abs()
    } else {
        0.0
    };
    let signal = rew.max(dprog).clamp(0.0, 1.0);
    1.0 + boost * signal
}

/// Weights a transition by step-level `delta_progress` jump and inverse-frequency rare feasible
/// Crafter actions (`action >= 7`), returning `1.0` on zero-jump walking steps.
#[must_use]
pub fn compute_step_sample_weight(
    domain_id: u8,
    action: usize,
    feasible: bool,
    delta_progress: f32,
    progress_boost: f32,
    rare_action_boost: f32,
) -> f32 {
    let jump_w = if progress_boost.is_finite() && progress_boost > 0.0 && delta_progress.is_finite()
    {
        1.0 + progress_boost * delta_progress.max(0.0).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let rare_w = if domain_id == DOMAIN_CRAFTER
        && action >= 7
        && feasible
        && rare_action_boost.is_finite()
        && rare_action_boost > 0.0
    {
        1.0 + rare_action_boost
    } else {
        1.0
    };
    jump_w.max(rare_w)
}

/// Inverse-frequency weight for rare crafting/submission teacher actions in policy CE loss.
#[must_use]
pub fn policy_rare_weight(
    domain_id: u8,
    teacher_action: usize,
    delta_progress: f32,
    boost: f32,
) -> f32 {
    if !boost.is_finite() || boost <= 0.0 {
        return 1.0;
    }
    if domain_id == DOMAIN_ZENDO {
        return if teacher_action >= crate::action_codec::ZENDO_EXP_COUNT {
            1.0 + boost
        } else {
            1.0
        };
    }
    match teacher_action {
        9 | 12 | 13 | 14 | 15 | 16 => 1.0 + 2.5 * boost,
        8 | 11 => 1.0 + boost,
        5 if delta_progress > 0.0 => 1.0 + 0.5 * boost,
        _ => 1.0,
    }
}

/// FiLM + SwiGLU modulation adapter conditioned on `domain_id` (`0 = crafter`, `1 = zendo`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoreModulationWeights {
    pub latent_dim: usize,
    pub domain_gamma: Vec<f32>,
    pub domain_beta: Vec<f32>,
    pub gate_w: DenseWeights,
    pub value_w: DenseWeights,
}

fn silu_scalar(x: f32) -> f32 {
    x / (1.0 + (-x.clamp(-30.0, 30.0)).exp())
}

impl CoreModulationWeights {
    #[must_use]
    pub fn init_seeded(latent_dim: usize, seed: u64) -> Self {
        let mut h = splitmix64(seed ^ 0xF11A_5316_0000_0001);
        let mut next_small = || -> f32 {
            h = splitmix64(h);
            ((((h >> 40) as f32) / 8_388_608.0) - 1.0) * 0.05
        };
        let mut domain_gamma = vec![1.0f32; NUM_DOMAINS * latent_dim];
        let mut domain_beta = vec![0.0f32; NUM_DOMAINS * latent_dim];
        for g in &mut domain_gamma {
            *g += next_small();
        }
        for b in &mut domain_beta {
            *b = next_small();
        }
        let mk_sq = |st: &mut u64| -> DenseWeights {
            let mut w = Vec::with_capacity(latent_dim * latent_dim);
            let scale = (2.0 / latent_dim.max(1) as f32).sqrt() * 0.25;
            for _ in 0..(latent_dim * latent_dim) {
                *st = splitmix64(*st);
                w.push((((((*st) >> 40) as f32) / 8_388_608.0) - 1.0) * scale);
            }
            DenseWeights {
                rows: latent_dim,
                cols: latent_dim,
                weight: w,
                bias: vec![0.0; latent_dim],
            }
        };
        Self {
            latent_dim,
            domain_gamma,
            domain_beta,
            gate_w: mk_sq(&mut h),
            value_w: mk_sq(&mut h),
        }
    }

    pub fn validate(&self, latent_dim: usize) -> Result<(), String> {
        if self.latent_dim != latent_dim {
            return Err("film latent_dim mismatch".to_string());
        }
        if self.domain_gamma.len() != NUM_DOMAINS * latent_dim
            || self.domain_beta.len() != NUM_DOMAINS * latent_dim
        {
            return Err("film gamma/beta len mismatch".to_string());
        }
        self.gate_w.validate(latent_dim, latent_dim, "film.gate")?;
        self.value_w
            .validate(latent_dim, latent_dim, "film.value")?;
        Ok(())
    }

    #[must_use]
    pub fn apply_cpu(&self, z: &[f32], domain_id: u8) -> Vec<f32> {
        let d = usize::from(domain_id) % NUM_DOMAINS;
        let off = d * self.latent_dim;
        let film: Vec<f32> = z
            .iter()
            .enumerate()
            .take(self.latent_dim)
            .map(|(i, &v)| v * self.domain_gamma[off + i] + self.domain_beta[off + i])
            .collect();
        let gate = self.gate_w.forward(&film);
        let val = self.value_w.forward(&film);
        film.iter()
            .zip(gate.iter().zip(val.iter()))
            .map(|(&f, (&g, &v))| f + silu_scalar(g) * v)
            .collect()
    }
}

/// Deterministically initialized random checkpoint for the `UNTRAINED` control.
#[must_use]
pub fn build_untrained_checkpoint(arch: NeuralArchConfig, seed: u64) -> JepaCheckpoint {
    let mut st = splitmix64(seed ^ 0xDEAD_BEEF_CAFE_0001);
    let mut mk_lin = |rows: usize, cols: usize| -> DenseWeights {
        let scale = (2.0 / (rows + cols).max(1) as f32).sqrt();
        let mut weight = Vec::with_capacity(rows * cols);
        for _ in 0..(rows * cols) {
            st = splitmix64(st);
            let u1 = (((st >> 40) as f32) + 1.0) / 16_777_217.0;
            st = splitmix64(st);
            let u2 = ((st >> 40) as f32) / 16_777_216.0;
            weight.push((-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos() * scale);
        }
        DenseWeights {
            rows,
            cols,
            weight,
            bias: vec![0.0; cols],
        }
    };
    let mk_ln = |d: usize| NormWeights {
        gamma: vec![1.0; d],
        beta: vec![0.0; d],
    };
    let (proj_w, proj_lo, proj_hi) = fit_orthogonal_projector(&[], seed);
    JepaCheckpoint {
        schema: NEURAL_CKPT_SCHEMA.to_string(),
        arch,
        enc1: mk_lin(arch.input_dim, arch.hidden_dim),
        ln1: mk_ln(arch.hidden_dim),
        enc2: mk_lin(arch.hidden_dim, arch.hidden_dim),
        ln2: mk_ln(arch.hidden_dim),
        enc_out: mk_lin(arch.hidden_dim, arch.latent_dim),
        pred1: mk_lin(arch.latent_dim + arch.action_dim, arch.hidden_dim),
        pln1: mk_ln(arch.hidden_dim),
        pred2: mk_lin(arch.hidden_dim, arch.hidden_dim),
        pln2: mk_ln(arch.hidden_dim),
        pred_out: mk_lin(arch.hidden_dim, arch.latent_dim),
        head_rf: mk_lin(arch.latent_dim, 2),
        proj_w,
        proj_lo,
        proj_hi,
        d_cal_quantile: 0.05,
        d_cal_residuals_count: 0,
        sigreg_stats: SigRegNormStats {
            mean_norm: 8.0,
            std_norm: 1.0,
            p95_norm: 12.0,
            p99_norm: 14.0,
            epps_pulley_stat: 0.1,
        },
        d_cal_linf_quantile: 0.05,
        core_mode: "isolated".to_string(),
        rollout_horizon: 1,
        input_noise_std: 0.0,
        denoiser_weight: 0.0,
        seed,
        feas_temperature: 1.0,
        denoiser_head: None,
        film_params: None,
        ext: None,
    }
}
