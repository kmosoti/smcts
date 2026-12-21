use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};
pub use smcts_bridge::BridgeReady;
pub use smcts_core::PhaseZeroMarker;
pub use smcts_jepa::JepaReady;
pub use smcts_verifier::VerifierReady;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceStubs {
    pub verifier: VerifierReady,
    pub jepa: JepaReady,
}

pub fn stub_summary_json(seed: u64) -> Result<String, serde_json::Error> {
    let _ = (PhaseZeroMarker::CoreReady, BridgeReady::CegarAndConformal);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let _ = rng.next_u64();
    let stubs = WorkspaceStubs {
        verifier: VerifierReady::CrafterAndZendo,
        jepa: JepaReady::Surrogate,
    };
    serde_json::to_string(&stubs)
}
