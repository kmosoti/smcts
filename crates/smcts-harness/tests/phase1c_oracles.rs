use smcts_harness::config::{
    AblationConfig, ControlMode, ExecMode, TargetAnchorMode, ZendoPlannerMode,
};
use smcts_harness::harvest::HarvestOptions;
use smcts_harness::harvest_rich::{RichHarvestOptions, run_harvest_rich_with_dagger};
use smcts_harness::neural_crafter::run_neural_crafter_with_diag;
use smcts_harness::neural_crafter_aux::{crafter_allowed_mask, crafter_state_key};
use smcts_harness::neural_eval::{
    NeuralBackend, NeuralCemExtOpts, NeuralCemPlanInput, NeuralPerfCounters, NeuralRunOptions,
    neural_cem_plan_ext,
};
use smcts_harness::spindle::SpindleSink;
use smcts_jepa::{
    ACTION_DIM, CRAFTER_ACTION_COUNT, DOMAIN_CRAFTER, JepaCheckpoint, NEURAL_LATENT_DIM,
    NeuralArchConfig, RICH_OBS_INPUT_DIM,
};
use smcts_verifier::{CrafterAction, CrafterConfig, CrafterEnv, CrafterTask, Tile};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

fn temp_test_dir(tag: &str) -> PathBuf {
    let root = std::env::var_os("TMPDIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let base = root.join(format!("smcts-p1c-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("create test dir");
    base
}

#[test]
fn sound_crafter_state_key_prevents_false_iron_pickaxe_and_front_tile_masking() {
    let env = CrafterEnv::new(CrafterConfig::new(CrafterTask::IronPickaxe, 50_001));
    let mut before = env.snapshot();
    before.inventory.wood = 1;
    before.inventory.stone = 4;
    before.inventory.wood_pickaxe = 1;
    before.inventory.stone_pickaxe = 1;
    before.tables_placed = 1;
    before.furnaces_placed = 1;
    before.inventory.coal = 0;
    before.inventory.iron = 0;

    let mut after_gather = before.clone();
    after_gather.inventory.coal = 1;
    after_gather.inventory.iron = 1;

    let k_before = crafter_state_key(&before);
    let k_after = crafter_state_key(&after_gather);
    assert_ne!(
        k_before, k_after,
        "gathering coal/iron must change CrafterStateKey so MakeIronPickaxe is never falsely masked"
    );

    let mut refuted = BTreeMap::new();
    let mut row = [false; CRAFTER_ACTION_COUNT];
    row[CrafterAction::MakeIronPickaxe.as_index()] = true;
    refuted.insert(k_before, row);
    let mask_before = crafter_allowed_mask(&refuted, k_before).expect("masked before");
    assert!(!mask_before[CrafterAction::MakeIronPickaxe.as_index()]);
    assert!(
        crafter_allowed_mask(&refuted, k_after).is_none(),
        "MakeIronPickaxe must be unmasked once coal & iron are gathered"
    );

    // Changing the tile directly in front of the player must also change the key.
    let mut front_changed = before.clone();
    let (fx, fy) = front_changed.facing.delta();
    let slot = ((2 + fy) as usize) * 5 + ((2 + fx) as usize);
    front_changed.local_patch[slot] = if front_changed.local_patch[slot] == Tile::Zombie {
        Tile::Grass
    } else {
        Tile::Zombie
    };
    assert_ne!(
        k_before,
        crafter_state_key(&front_changed),
        "front tile change must invalidate stale Do/Place masks"
    );

    // Changing a non-facing cardinal neighbor (e.g. a moving Zombie or mined Tree)
    // must also invalidate stale directional Move masks.
    let mut side_changed = before.clone();
    let (sx, sy) = match side_changed.facing.delta() {
        (0, _) => (1isize, 0isize),
        _ => (0isize, 1isize),
    };
    let sslot = ((2 + sy) as usize) * 5 + ((2 + sx) as usize);
    side_changed.local_patch[sslot] = if side_changed.local_patch[sslot].is_walkable() {
        Tile::Zombie
    } else {
        Tile::Grass
    };
    assert_ne!(
        k_before,
        crafter_state_key(&side_changed),
        "cardinal walkability change must invalidate stale directional R- masks"
    );
}

#[test]
fn live_crafter_c2_triggers_real_cegar_splits_and_anchor_none_works() {
    assert_eq!(
        TargetAnchorMode::parse("none"),
        Some(TargetAnchorMode::None)
    );
    assert_eq!(TargetAnchorMode::parse("off"), Some(TargetAnchorMode::None));

    let arch = NeuralArchConfig {
        input_dim: RICH_OBS_INPUT_DIM,
        hidden_dim: 24,
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: ACTION_DIM,
    };
    let ckpt = JepaCheckpoint::untrained_seeded(arch, 1234);
    let backend = NeuralBackend::Cpu(&ckpt);
    let mut perf = NeuralPerfCounters::default();
    let opts = NeuralRunOptions {
        target_anchor: TargetAnchorMode::None,
        exec_mode: ExecMode::Receding,
        zendo_planner: ZendoPlannerMode::Exact,
        cem_horizon: 3,
        ..NeuralRunOptions::default()
    };

    let mut total_splits = 0u32;
    for seed in 50_010..50_016 {
        let (recs, diags) = run_neural_crafter_with_diag(
            &backend,
            &[],
            CrafterTask::WoodTable,
            AblationConfig::C2,
            opts,
            64,
            seed,
            &mut perf,
            None,
        )
        .expect("live C2 run");
        assert_eq!(recs.len(), diags.len());
        total_splits += recs.last().map_or(0, |r| r.cegar_splits);
    }
    assert!(
        total_splits > 0,
        "live C2 Crafter rollouts must trigger >= 1 real CEGAR split (got {total_splits})"
    );
}

#[test]
fn spindle_sink_trips_circuit_breaker_on_consecutive_full_replies() {
    let dir = temp_test_dir("spindle-cb");
    let sock = dir.join("fake.sock");
    fs::write(&sock, b"").expect("touch fake sock");
    let script = dir.join("full_adapter.sh");
    fs::write(
        &script,
        "#!/bin/sh\nwhile IFS= read -r l; do\ncase \"$l\" in \
         *'\"command\":\"flush\"'*) printf '{\"receipt\":null}\\n' ;; \
         *) printf '{\"admission\":\"full\"}\\n' ;; esac\ndone\n",
    )
    .expect("write mock adapter");
    let mut perms = fs::metadata(&script).expect("stat").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&script, perms).expect("chmod");

    let mut sink = SpindleSink::connect_with_adapter(Some(&sock), script.to_str());
    assert!(sink.is_active());
    for i in 0..20u32 {
        sink.record_metric("smcts.test", "1", f64::from(i), "gauge", false);
    }
    assert!(
        !sink.is_active(),
        "circuit breaker must trip after 8 consecutive WAL-full failures"
    );
    assert!(
        sink.stats().rejected <= 8 && sink.stats().errors >= 1,
        "must stop retrying once circuit trips (rejected={}, errors={})",
        sink.stats().rejected,
        sink.stats().errors
    );
    sink.finish();
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn late_tech_curriculum_and_dagger_harvest_are_deterministic_and_populate_iron_furnace_sword() {
    let d1 = temp_test_dir("dag-w1");
    let d2 = temp_test_dir("dag-w2");
    let ckpt_path = d1.join("dagger.ckpt.json");
    let arch = NeuralArchConfig {
        input_dim: RICH_OBS_INPUT_DIM,
        hidden_dim: 16,
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: ACTION_DIM,
    };
    let ckpt = JepaCheckpoint::untrained_seeded(arch, 55);
    fs::write(&ckpt_path, serde_json::to_string(&ckpt).expect("ser")).expect("write ckpt");

    let mk = |dir: PathBuf, workers: usize| RichHarvestOptions {
        base: HarvestOptions {
            out_dir: dir,
            train_seeds: 12,
            val_seeds: 1,
            cal_seeds: 1,
            max_steps: 128,
            base_seed: 51_000,
        },
        curriculum_prefixes: true,
        contrastive_negatives: true,
        workers,
    };
    let m1 = run_harvest_rich_with_dagger(&mk(d1.clone(), 1), Some(&ckpt_path)).expect("w1");
    let m2 = run_harvest_rich_with_dagger(&mk(d2.clone(), 2), Some(&ckpt_path)).expect("w2");
    assert_eq!(
        m1.train.sha256, m2.train.sha256,
        "DAgger harvest deterministic"
    );
    let acts = &m1.train.distinct_feasible_by_action;
    assert!(
        acts.get("make_iron_pickaxe").copied().unwrap_or(0) > 0,
        "late-tech curriculum must harvest feasible make_iron_pickaxe rows: {acts:?}"
    );
    assert!(
        acts.get("place_furnace").copied().unwrap_or(0) > 0,
        "late-tech curriculum must harvest feasible place_furnace rows: {acts:?}"
    );
    assert!(
        acts.get("make_wood_sword").copied().unwrap_or(0) > 0,
        "SurvivalHazard curriculum must harvest feasible make_wood_sword rows: {acts:?}"
    );
    let _ = fs::remove_dir_all(&d1);
    let _ = fs::remove_dir_all(&d2);
}

#[test]
fn policy_prior_suppresses_stale_hint_action_override() {
    let arch = NeuralArchConfig {
        input_dim: RICH_OBS_INPUT_DIM,
        hidden_dim: 16,
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: ACTION_DIM,
    };
    let ckpt = JepaCheckpoint::untrained_seeded(arch, 91);
    let backend = NeuralBackend::Cpu(&ckpt);
    let z = [0.1f32; NEURAL_LATENT_DIM];
    let mu = ckpt.domain_mu_prior_cell(DOMAIN_CRAFTER);
    let mk_inp = |hint: Option<usize>| NeuralCemPlanInput {
        backend: &backend,
        ensemble: &[],
        domain_id: DOMAIN_CRAFTER,
        z_curr: &z,
        mu_prior: &mu,
        goal_anchor: None,
        exclusions: &[],
        cfg: AblationConfig::A3,
        conformal_r: 0.0,
        annealed: false,
        control_mode: ControlMode::default(),
        hint_action: hint,
        allowed_actions: None,
        denoiser_weight: 0.0,
        disagreement_threshold: 0.0,
        potential_shaping: true,
        budget: 64,
        horizon: 3,
        seed: 777,
    };
    let ext = NeuralCemExtOpts {
        exact_enum: false,
        value_weight: 2.0,
        policy_weight: 0.95,
        feas_log_weight: 0.2,
    };
    let mut p1 = NeuralPerfCounters::default();
    let mut p2 = NeuralPerfCounters::default();
    let r_none = neural_cem_plan_ext(&mk_inp(None), &ext, &mut p1).expect("no hint");
    let r_hint = neural_cem_plan_ext(&mk_inp(Some(3)), &ext, &mut p2).expect("with hint");
    assert_eq!(
        r_none.actions, r_hint.actions,
        "stale hint_action must not perturb CEM sampling when policy_weight > 0"
    );
}
