pub mod cem;
pub mod embed;
pub mod energy;
pub mod world_model;

pub use cem::{CemCandidate, CemConfig, CemOutcome, CemPlanner};
pub use embed::{
    CrafterFeatures, LATENT_DIM, LatentVec, ZendoFeatures, encode_crafter, encode_zendo,
};
pub use energy::{
    EnergyConfig, ExclusionBox, blend_prior_anchor, dist_box_padded, evaluate_energy,
};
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
