pub mod crafter;
pub mod metamath;
pub mod zendo;

pub use crafter::{
    CrafterAction, CrafterConfig, CrafterEnv, CrafterSnapshot, CrafterTask, CrafterViolation,
    Direction, Inventory, SegmentCheck, SegmentViolation, StepOutcome, Tile, Vitals,
};
pub use zendo::{
    FeatureAtom, HypothesisVerdict, Koan, LabeledKoan, Piece, ZColor, ZOrientation, ZShape, ZSize,
    ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily, ZendoSegmentCheck, ZendoSnapshot,
    ZendoViolation,
};

use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerifierReady {
    CrafterAndZendo,
}

#[must_use]
pub fn seeded_probe_u64(seed: u64) -> u64 {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    rng.next_u64()
}
