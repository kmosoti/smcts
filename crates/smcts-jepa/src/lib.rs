pub mod action_codec;
pub mod cem;
pub mod checkpoint;
pub mod core_mode;
pub mod embed;
pub mod energy;
pub mod ext_weights;
pub mod input_noise;
#[cfg(feature = "neural-burn")]
pub mod neural_burn;
#[cfg(feature = "neural-burn")]
pub mod neural_burn_ext;
#[cfg(feature = "neural-burn")]
pub mod neural_burn_io;
#[cfg(feature = "neural-burn")]
pub mod neural_codec;
#[cfg(feature = "neural-burn")]
pub mod neural_loss;
#[cfg(feature = "neural-burn")]
pub mod neural_runtime;
#[cfg(feature = "neural-burn")]
pub mod neural_train;
#[cfg(feature = "neural-burn")]
pub mod neural_train_types;
pub mod rich_obs;
pub mod sigreg;
#[cfg(feature = "neural-burn")]
pub mod train_calib;
#[cfg(feature = "neural-burn")]
pub mod train_metrics;
#[cfg(feature = "neural-burn")]
pub mod train_rollout;
#[cfg(feature = "neural-burn")]
pub mod train_step;
pub mod weights;
pub mod world_model;

pub use action_codec::{
    CRAFTER_ACTION_COUNT, ZENDO_EXP_COUNT, ZENDO_MOVE_COUNT, ZENDO_RULE_COUNT, domain_action_count,
    encode_action_vec,
};
pub use cem::{CemCandidate, CemConfig, CemOutcome, CemPlanner};
pub use checkpoint::{
    ACTION_DIM, JepaCheckpoint, NEURAL_CKPT_SCHEMA, NEURAL_LATENT_DIM, NeuralArchConfig,
    NeuralStepOutput, OBS_INPUT_DIM, SigRegNormStats, fit_orthogonal_projector, fit_pca_projector,
    pack_obs_input, sigreg_diagnostics_from_latents,
};
pub use core_mode::{
    CoreMode, CoreModulationWeights, DOMAIN_CRAFTER, DOMAIN_ZENDO, DomainFilter,
    compute_progress_weight, compute_step_sample_weight,
};
pub use embed::{
    CrafterFeatures, LATENT_DIM, LatentVec, ZendoFeatures, encode_crafter, encode_zendo,
};
pub use energy::{
    EnergyConfig, ExclusionBox, blend_prior_anchor, dist_box_padded, evaluate_energy,
    point_in_exclusion_padded,
};
pub use ext_weights::{JepaExtWeights, MlpHeadWeights, POLICY_ACTION_DIM, RF_ACTION_INPUT_DIM};
pub use input_noise::InputNoise;
pub use rich_obs::{
    RICH_AUX_DIM, RICH_OBS_INPUT_DIM, RICH_PATCH_DIM, pack_obs_for_dim, pack_obs_rich_crafter,
    pack_obs_rich_zendo,
};
pub use sigreg::{fit_feasibility_temperature, split_conformal_quantile_slice};
pub use world_model::{EpsilonLevel, LatentStepPrediction, predict_step, splitmix64};

use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JepaReady {
    Surrogate,
}

pub fn seeded_probe_u64(seed: u64) -> u64 {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    rng.next_u64()
}
