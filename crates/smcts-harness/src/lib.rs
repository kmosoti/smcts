pub mod config;
pub mod core_loop;
pub mod crafter_path;
pub mod crafter_plan;
pub mod crafter_runner;
pub mod features;
pub mod pilot;
pub mod report;
pub mod schemas;
pub mod telemetry;
pub mod zendo_runner;

pub use config::{AblationConfig, BUDGET_LADDER, EPSILON_LEVELS, EnvKind, RunSpec, TaskKind};
pub use pilot::{PilotOptions, PilotSummary, run_pilot, run_single, run_single_ladder};
pub use report::{
    BootstrapCi, DEFAULT_N_BOOT, HypothesisEvaluation, HypothesisStatus, PilotReport,
    generate_report, load_records_from_dir, paired_bootstrap_ci, write_report_json,
};
pub use smcts_bridge::BridgeReady;
pub use smcts_core::PhaseZeroMarker;
pub use smcts_jepa::JepaReady;
pub use smcts_verifier::VerifierReady;
pub use telemetry::PilotRecord;
