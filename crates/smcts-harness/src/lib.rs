pub mod a2ui;
pub mod a2ui_build;
pub mod config;
pub mod config_modes;
pub mod core_loop;
pub mod crafter_path;
pub mod crafter_plan;
pub mod crafter_runner;
pub mod features;
pub mod features_rich;
pub mod features_zendo;
pub mod features_zendo_rich;
pub mod harvest;
pub mod harvest_bin;
pub mod harvest_dagger;
pub mod harvest_env;
pub mod harvest_rich;
pub mod harvest_rich_crafter;
pub mod harvest_rich_zendo;
pub mod live_emitter;
pub mod metamath;
pub mod neural_backend;
pub mod neural_cli;
pub mod neural_cli_args;
pub mod neural_crafter;
pub mod neural_crafter_aux;
pub mod neural_crafter_step;
pub mod neural_diag;
pub mod neural_eval;
pub mod neural_eval_rollout;
pub mod neural_eval_score;
pub mod neural_guided;
pub mod neural_schedule;
pub mod neural_train_cli;
pub mod neural_zendo;
pub mod pilot;
pub mod pilot_live;
pub mod refute_loop;
pub mod report;
pub mod report_types;
pub mod schemas;
pub mod sha256;
pub mod spindle;
pub mod spindle_wire;
pub mod stats;
pub mod teacher_room;
pub mod telemetry;
pub mod watch_http;
pub mod watch_server;
pub mod watch_spindle;
pub mod zendo_policy;
pub mod zendo_runner;

pub use a2ui::{
    A2UI_VERSION, A2uiComponent, A2uiDataModel, A2uiFrame, ContinuousLatentModel, EnvironmentModel,
    PilotStreamModel, SymbolicStrataModel, bootstrap_frame,
};
pub use config::{AblationConfig, BUDGET_LADDER, EPSILON_LEVELS, EnvKind, RunSpec, TaskKind};
pub use harvest::{
    HARVEST_SCHEMA_VERSION, HarvestManifest, HarvestOptions, HarvestSplitSummary, TrajectoryRecord,
    run_harvest, sha256_hex,
};
pub use live_emitter::LiveEmitter;
pub use pilot::{
    PilotOptions, PilotSummary, run_pilot, run_pilot_live, run_pilot_with_options, run_single,
    run_single_ladder, run_single_live, run_single_with_spindle,
};
pub use report::{
    BootstrapCi, DEFAULT_N_BOOT, HypothesisEvaluation, HypothesisStatus, PilotReport,
    generate_report, load_records_from_dir, paired_bootstrap_ci, write_report_json,
};
pub use smcts_bridge::BridgeReady;
pub use smcts_core::PhaseZeroMarker;
pub use smcts_jepa::JepaReady;
pub use smcts_verifier::VerifierReady;
pub use spindle::{SpindleSink, SpindleStats, resolve_spindle_socket};
pub use telemetry::PilotRecord;
pub use watch_server::{
    EMBEDDED_INDEX_HTML, LiveEpisodeArgs, WatchConfig, WatchHandle, start_watch_server,
    start_watch_server_with_spindle,
};
