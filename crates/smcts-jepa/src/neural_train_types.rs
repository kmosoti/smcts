use crate::checkpoint::{OBS_INPUT_DIM, SigRegNormStats};
use crate::core_mode::{CoreMode, DomainFilter};
use crate::input_noise::InputNoise;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainSample {
    pub obs: [f32; OBS_INPUT_DIM],
    pub action: usize,
    pub next_obs: [f32; OBS_INPUT_DIM],
    pub reward: f32,
    pub progress: f32,
    pub feasible: bool,
    pub delta_progress: f32,
    pub domain_id: u8,
}

/// Variable-width (`49D` legacy or `200D` rich) training transition carrying optional
/// Monte-Carlo return supervision (`mc_return`, `next_mc_return`) and teacher policy action.
#[derive(Debug, Clone, PartialEq)]
pub struct RichTrainSample {
    pub obs: Vec<f32>,
    pub action: usize,
    pub next_obs: Vec<f32>,
    pub reward: f32,
    pub progress: f32,
    pub feasible: bool,
    pub delta_progress: f32,
    pub domain_id: u8,
    pub mc_return: f32,
    pub next_mc_return: f32,
    pub has_value_target: bool,
    pub teacher_action: Option<usize>,
}

impl From<&TrainSample> for RichTrainSample {
    fn from(s: &TrainSample) -> Self {
        Self {
            obs: s.obs.to_vec(),
            action: s.action,
            next_obs: s.next_obs.to_vec(),
            reward: s.reward,
            progress: s.progress,
            feasible: s.feasible,
            delta_progress: s.delta_progress,
            domain_id: s.domain_id,
            mc_return: s.reward,
            next_mc_return: 0.0,
            has_value_target: false,
            teacher_action: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NeuralTrainConfig {
    pub epochs: usize,
    pub batch_size: usize,
    pub lr: f64,
    pub weight_decay: f32,
    pub lambda_sigreg: f32,
    pub lambda_prog: f32,
    pub lambda_rf: f32,
    pub hidden_dim: usize,
    pub seed: u64,
    pub use_cuda: bool,
}

impl Default for NeuralTrainConfig {
    fn default() -> Self {
        Self {
            epochs: 25,
            batch_size: 256,
            lr: 1.5e-3,
            weight_decay: 1e-4,
            lambda_sigreg: 0.01,
            lambda_prog: 0.25,
            lambda_rf: 0.20,
            hidden_dim: 512,
            seed: 2026,
            use_cuda: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Phase1aTrainOpts {
    pub rollout_horizon: usize,
    pub input_noise_std: f32,
    /// See [`InputNoise::mix`].
    #[serde(default)]
    pub input_noise_mix: f32,
    pub lambda_denoiser: f32,
    pub lambda_radial_tail: f32,
    pub core_mode: CoreMode,
    #[serde(default)]
    pub progress_boost: f32,
    #[serde(default)]
    pub policy_rare_boost: f32,
    #[serde(default)]
    pub domain_filter: DomainFilter,
}

impl Phase1aTrainOpts {
    #[must_use]
    pub const fn input_noise(&self) -> InputNoise {
        InputNoise {
            std: self.input_noise_std,
            mix: self.input_noise_mix,
        }
    }
}

impl Default for Phase1aTrainOpts {
    fn default() -> Self {
        Self {
            rollout_horizon: 1,
            input_noise_std: 0.0,
            input_noise_mix: 0.0,
            lambda_denoiser: 0.10,
            lambda_radial_tail: 0.05,
            core_mode: CoreMode::Isolated,
            progress_boost: 0.0,
            policy_rare_boost: 0.0,
            domain_filter: DomainFilter::All,
        }
    }
}

/// Phase 1-B training extensions (ablatable one factor at a time alongside `Phase1aTrainOpts`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Phase1bTrainOpts {
    pub input_dim: usize,
    pub use_action_rf: bool,
    pub use_film_norm: bool,
    pub use_bce_feas: bool,
    pub neg_feas_weight: f32,
    pub lambda_value: f32,
    pub lambda_policy: f32,
    pub lambda_moment: f32,
    pub ema_decay: f32,
    pub cosine_lr: bool,
    pub grad_clip_norm: f32,
    pub rollout_batch: usize,
}

impl Default for Phase1bTrainOpts {
    fn default() -> Self {
        Self {
            input_dim: OBS_INPUT_DIM,
            use_action_rf: false,
            use_film_norm: false,
            use_bce_feas: false,
            neg_feas_weight: 2.5,
            lambda_value: 0.0,
            lambda_policy: 0.0,
            lambda_moment: 0.05,
            ema_decay: 0.0,
            cosine_lr: false,
            grad_clip_norm: 0.0,
            rollout_batch: 32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeuralTrainReport {
    pub initial_loss: f32,
    pub final_loss: f32,
    pub val_pred_mse: f32,
    pub val_sigreg: f32,
    pub d_cal_quantile: f32,
    pub d_cal_linf_quantile: f32,
    pub d_cal_residuals_count: usize,
    pub feas_temperature: f32,
    pub sigreg_stats: SigRegNormStats,
    pub param_count: usize,
    pub epochs_run: usize,
    pub rollout_horizon: usize,
    pub core_mode: String,
    #[serde(default)]
    pub progress_boost: f32,
    #[serde(default)]
    pub input_noise_mix: f32,
    #[serde(default)]
    pub domain_filter: String,
    #[serde(default)]
    pub rollout_windows_total: usize,
    #[serde(default)]
    pub rollout_windows_used: usize,
    #[serde(default)]
    pub rollout_window_coverage: f32,
    #[serde(default)]
    pub rollout_episodes_used: usize,
    #[serde(default)]
    pub rollout_maps_used: usize,
    #[serde(default)]
    pub crafter_cal_norm_mse: f32,
    #[serde(default)]
    pub crafter_cal_within_action_auroc: f32,
    #[serde(default)]
    pub zendo_cal_norm_mse: f32,
    #[serde(default)]
    pub crafter_blocked_move_auroc: f32,
    #[serde(default)]
    pub zendo_submit_auroc: f32,
    #[serde(default)]
    pub crafter_mu_norm: f32,
    #[serde(default)]
    pub zendo_mu_norm: f32,
    pub wall_ms: u64,
}
