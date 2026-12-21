use smcts_bridge::CELL_DIM;
use smcts_core::{BacktrackMode, RMinusMode};
use smcts_harness::config::{
    AblationConfig, BUDGET_LADDER, EPSILON_LEVELS, EnvKind, RunSpec, TaskKind,
};
use smcts_harness::pilot::run_single;
use smcts_jepa::{EpsilonLevel, LATENT_DIM};
use smcts_verifier::{CrafterTask, ZendoRuleFamily};
use std::process::Command;

#[test]
fn latent_and_bridge_dimensions_match_24() {
    assert_eq!(LATENT_DIM, 24);
    assert_eq!(CELL_DIM, 24);
    assert_eq!(LATENT_DIM, CELL_DIM);
    assert_eq!(BUDGET_LADDER, [64, 128, 256]);
    assert_eq!(EPSILON_LEVELS.len(), 4);
}

#[test]
fn nine_configuration_ablation_matrix_matches_spec() {
    assert_eq!(AblationConfig::ALL.len(), 9);

    let cases = [
        (
            AblationConfig::B0,
            false,
            RMinusMode::None,
            BacktrackMode::None,
            false,
            0u8,
            true,
            false,
        ),
        (
            AblationConfig::B1,
            true,
            RMinusMode::None,
            BacktrackMode::None,
            false,
            0u8,
            true,
            false,
        ),
        (
            AblationConfig::A1,
            true,
            RMinusMode::AppendOnly,
            BacktrackMode::ChronoBt,
            true,
            4u8,
            true,
            true,
        ),
        (
            AblationConfig::A2,
            true,
            RMinusMode::TwoTiered,
            BacktrackMode::NonChrono,
            true,
            4u8,
            true,
            true,
        ),
        (
            AblationConfig::A3,
            true,
            RMinusMode::TwoTiered,
            BacktrackMode::ChronoBt,
            true,
            4u8,
            true,
            true,
        ),
        (
            AblationConfig::C1,
            true,
            RMinusMode::TwoTiered,
            BacktrackMode::ChronoBt,
            true,
            0u8,
            true,
            true,
        ),
        (
            AblationConfig::C2,
            true,
            RMinusMode::TwoTiered,
            BacktrackMode::ChronoBt,
            true,
            4u8,
            true,
            true,
        ),
        (
            AblationConfig::D1,
            true,
            RMinusMode::TwoTiered,
            BacktrackMode::ChronoBt,
            true,
            4u8,
            false,
            false,
        ),
        (
            AblationConfig::D2,
            true,
            RMinusMode::TwoTiered,
            BacktrackMode::ChronoBt,
            true,
            4u8,
            true,
            true,
        ),
    ];

    for (cfg, r_plus, r_minus, bt, phase, d_max, grounded, conformal) in cases {
        assert_eq!(cfg.r_plus_clamping(), r_plus, "{cfg:?} r_plus");
        assert_eq!(cfg.r_minus_mode(), r_minus, "{cfg:?} r_minus");
        assert_eq!(cfg.backtrack_mode(), bt, "{cfg:?} backtrack");
        assert_eq!(cfg.phase_saving(), phase, "{cfg:?} phase_saving");
        assert_eq!(cfg.cegar_d_max(), d_max, "{cfg:?} cegar_d_max");
        assert_eq!(cfg.energy_grounded(), grounded, "{cfg:?} energy_grounded");
        assert_eq!(cfg.conformal_enabled(), conformal, "{cfg:?} conformal");
        let parsed = AblationConfig::parse(cfg.as_str()).expect("parse ablation config");
        assert_eq!(parsed, cfg);
    }
}

#[test]
fn h0_a3_at_epsilon_zero_solves_all_baseline_sanity_tasks() {
    for task in TaskKind::all_tasks() {
        for seed in 0..3_u64 {
            let rec = run_single(RunSpec {
                task,
                config: AblationConfig::A3,
                epsilon: EpsilonLevel::Zero,
                budget: 256,
                seed,
            })
            .expect("A3 epsilon=0 run succeeds");
            assert!(
                rec.solved,
                "H0 sanity failed on {:?} seed={seed}: {:?}",
                task, rec
            );
            assert!(rec.predictor_step_evals > 0);
            assert!(rec.verifier_calls > 0);
        }
    }
}

#[test]
fn cli_run_subcommand_executes_all_nine_configs_deterministically() {
    let bin = env!("CARGO_BIN_EXE_smcts");
    for cfg in AblationConfig::ALL {
        let out = Command::new(bin)
            .args([
                "run",
                "--env",
                "crafter",
                "--task",
                "WoodTable",
                "--config",
                cfg.as_str(),
                "--epsilon",
                "0.01",
                "--budget",
                "128",
                "--seed",
                "7",
            ])
            .output()
            .expect("invoke smcts run");
        assert!(
            out.status.success(),
            "smcts run failed for {}: {}",
            cfg.as_str(),
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        let parsed: serde_json::Value =
            serde_json::from_str(stdout.trim()).expect("valid JSON from smcts run");
        assert_eq!(parsed["env"], "crafter");
        assert_eq!(parsed["task"], "WoodTable");
        assert_eq!(parsed["config"], cfg.as_str());
        assert_eq!(parsed["budget"], 128);
        assert_eq!(parsed["seed"], 7);
    }

    let z_out = Command::new(bin)
        .args([
            "run",
            "--env",
            "zendo",
            "--task",
            "Conjunctive",
            "--config",
            "A3",
            "--epsilon",
            "0",
            "--budget",
            "256",
            "--seed",
            "2",
        ])
        .output()
        .expect("invoke smcts run zendo");
    assert!(z_out.status.success());
    let z_json: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&z_out.stdout).trim()).expect("zendo json");
    assert_eq!(z_json["env"], "zendo");
    assert_eq!(z_json["solved"], true);

    assert_eq!(
        TaskKind::parse(EnvKind::Crafter, "IronPickaxe"),
        Some(TaskKind::Crafter(CrafterTask::IronPickaxe))
    );
    assert_eq!(
        TaskKind::parse(EnvKind::Zendo, "ParityAndColor"),
        Some(TaskKind::Zendo(ZendoRuleFamily::ParityAndColor))
    );
}
