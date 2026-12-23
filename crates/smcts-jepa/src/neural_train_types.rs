use crate::checkpoint::{OBS_INPUT_DIM, SigRegNormStats};
use crate::core_mode::{CoreMode, DomainFilter};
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
    pub lambda_denoiser: f32,
    pub lambda_radial_tail: f32,
    pub core_mode: CoreMode,
    #[serde(default)]
    pub progress_boost: f32,
    #[serde(default)]
    pub domain_filter: DomainFilter,
}

impl Default for Phase1aTrainOpts {
    fn default() -> Self {
        Self {
            rollout_horizon: 1,
            input_noise_std: 0.0,
            lambda_denoiser: 0.10,
            lambda_radial_tail: 0.05,
            core_mode: CoreMode::Isolated,
            progress_boost: 0.0,
            domain_filter: DomainFilter::All,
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
    pub wall_ms: u64,
}
