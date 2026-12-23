use smcts_bridge::{CegarPolicy, CellRegistry, HyperCell};
use smcts_core::provenance::AtomKind;
use smcts_core::types::{ActionId, Lit, Stage};
use smcts_core::{Observation, SmctsCore};
use smcts_harness::config::{AblationConfig, ExecMode, ZendoPlannerMode};
use smcts_harness::features_rich::{
    crafter_dense_progress, crafter_snapshot_to_rich_obs, zendo_history_to_rich_obs,
};
use smcts_harness::harvest::HarvestOptions;
use smcts_harness::harvest_bin::read_bin_shard;
use smcts_harness::harvest_rich::{RichHarvestOptions, run_harvest_rich};
use smcts_harness::neural_crafter::run_neural_crafter_with_diag;
use smcts_harness::neural_eval::{
    NeuralBackend, NeuralCemExtOpts, NeuralCemPlanInput, NeuralPerfCounters, NeuralRunOptions,
    neural_cem_plan_ext,
};
use smcts_harness::refute_loop::handle_refutation_at_step;
use smcts_harness::sha256::sha256_hex;
use smcts_harness::spindle::resolve_spindle_socket;
use smcts_jepa::{
    ACTION_DIM, DOMAIN_ZENDO, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig,
    RICH_OBS_INPUT_DIM,
};
use smcts_verifier::{
    CrafterConfig, CrafterEnv, CrafterTask, Koan, LabeledKoan, Piece, ZColor, ZOrientation, ZShape,
    ZSize, ZendoRuleFamily, ZendoSnapshot,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn temp_test_dir(tag: &str) -> PathBuf {
    let root = std::env::var_os("TMPDIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let base = root.join(format!("smcts-test-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).expect("create test dir");
    base
}

#[test]
fn rich_crafter_obs_unaliases_table_coal_vitals_and_task() {
    let env_a = CrafterEnv::new(CrafterConfig::new(CrafterTask::StonePickaxe, 40_001));
    let env_b = CrafterEnv::new(CrafterConfig::new(CrafterTask::IronPickaxe, 40_001));
    let mut snap_a = env_a.snapshot();
    let snap_b = env_b.snapshot();
    let obs_a = crafter_snapshot_to_rich_obs(&snap_a);
    let obs_b = crafter_snapshot_to_rich_obs(&snap_b);
    assert_ne!(obs_a, obs_b, "task one-hot must differentiate SP vs IP");

    snap_a.nearest_table = Some((2, -1));
    snap_a.nearest_coal = Some((-3, 2));
    snap_a.vitals.food = 4;
    let obs_mod = crafter_snapshot_to_rich_obs(&snap_a);
    assert_ne!(
        obs_a, obs_mod,
        "nearest_table/coal/food must appear in 200D obs"
    );

    snap_a.inventory.wood = 2;
    assert!(
        crafter_dense_progress(&snap_a) > 0.0,
        "dense progress must reward early wood on StonePickaxe"
    );
}

#[test]
fn rich_zendo_obs_distinguishes_color_parity_purely_from_history() {
    let mk_piece = |color, grounded| Piece {
        color,
        size: ZSize::Small,
        shape: ZShape::Pyramid,
        orientation: ZOrientation::Upright,
        grounded,
    };
    let even_red = Koan {
        pieces: vec![
            mk_piece(ZColor::Red, true),
            mk_piece(ZColor::Red, false),
            mk_piece(ZColor::Blue, true),
        ],
    };
    let odd_red = Koan {
        pieces: vec![
            mk_piece(ZColor::Red, true),
            mk_piece(ZColor::Blue, false),
            mk_piece(ZColor::Blue, true),
        ],
    };
    let mk_snap = |pos_k: Koan, neg_k: Koan| ZendoSnapshot {
        seed: 42,
        step: 2,
        max_steps: 32,
        family: ZendoRuleFamily::ParityAndColor,
        solved: false,
        active_hypothesis: None,
        consistent_rule_count: 10,
        positive_count: 1,
        negative_count: 1,
        history: vec![
            LabeledKoan {
                koan: pos_k,
                follows_rule: true,
            },
            LabeledKoan {
                koan: neg_k,
                follows_rule: false,
            },
        ],
    };
    let s1 = mk_snap(even_red.clone(), odd_red.clone());
    let s2 = mk_snap(odd_red, even_red);
    let o1 = zendo_history_to_rich_obs(&s1);
    let o2 = zendo_history_to_rich_obs(&s2);
    // aux[18] is Red even-count contrast: >0.5 for even-Red positive, <0.5 for odd-Red positive
    let idx = 24 + 18;
    assert!(
        o1[idx] > 0.75,
        "expected high even-Red contrast: {}",
        o1[idx]
    );
    assert!(
        o2[idx] < 0.25,
        "expected low even-Red contrast: {}",
        o2[idx]
    );
}

#[test]
fn binary_shard_harvest_streaming_roundtrip_contiguous_zendo_and_balanced_bfs() {
    let d1 = temp_test_dir("bin-w1");
    let d2 = temp_test_dir("bin-w2");
    let mk_opts = |dir: PathBuf, workers: usize| RichHarvestOptions {
        base: HarvestOptions {
            out_dir: dir,
            train_seeds: 4,
            val_seeds: 1,
            cal_seeds: 1,
            max_steps: 48,
            base_seed: 41_000,
        },
        curriculum_prefixes: true,
        contrastive_negatives: true,
        workers,
    };
    let m1 = run_harvest_rich(&mk_opts(d1.clone(), 1)).expect("harvest w1");
    let m2 = run_harvest_rich(&mk_opts(d2.clone(), 2)).expect("harvest w2");
    assert_eq!(
        m1.train.sha256, m2.train.sha256,
        "parallel harvest must be deterministic"
    );
    let raw = fs::read(d1.join("train.bin")).expect("read train.bin");
    assert_eq!(sha256_hex(&raw), m1.train.sha256);

    let recs = read_bin_shard(&d1.join("train.bin"), None).expect("decode train.bin");
    assert_eq!(recs.len(), m1.train.transitions);
    let mut zendo_steps: BTreeMap<u64, Vec<u16>> = BTreeMap::new();
    let mut contrastive_infeas = 0usize;
    let mut dir_counts = [0usize; 4];
    for r in &recs {
        if r.is_contrastive() && !r.is_feasible() {
            contrastive_infeas += 1;
        }
        if r.domain_id == DOMAIN_ZENDO && !r.is_contrastive() {
            zendo_steps.entry(r.episode_id).or_default().push(r.step);
        }
        if r.domain_id == 0 && !r.is_contrastive() && (1..=4).contains(&r.action) {
            dir_counts[usize::from(r.action - 1)] += 1;
        }
    }
    assert!(
        contrastive_infeas > 0,
        "must harvest contrastive infeasible probes"
    );
    assert!(!zendo_steps.is_empty());
    for (ep, steps) in &zendo_steps {
        for (i, &st) in steps.iter().enumerate() {
            assert_eq!(
                usize::from(st),
                i,
                "Zendo ep {ep} must have contiguous steps (no dedup gaps)"
            );
        }
    }
    let horiz = dir_counts[0] + dir_counts[1];
    let vert = dir_counts[2] + dir_counts[3];
    assert!(
        vert > 0 && horiz > 0,
        "both horizontal ({horiz}) and vertical ({vert}) moves must be present"
    );
    let _ = fs::remove_dir_all(&d1);
    let _ = fs::remove_dir_all(&d2);
}

#[test]
fn reachable_cegar_splits_exact_zendo_and_prefix_mode_work() {
    // 1. Reachable CEGAR under C2 + phase1_hysteresis (must NOT deadlock at neg_count=1!)
    let mut core = SmctsCore::new(AblationConfig::C2.core_config(64));
    let mut reg = CellRegistry::new();
    let cid = reg.allocate_id();
    let cell = HyperCell {
        id: cid,
        lo: [0.0; 24],
        hi: [0.4; 24],
        depth: 0,
        split_dim: None,
    };
    let mut arena_cp = core.arena().clone();
    reg.register_cell(cell, &mut arena_cp);
    let g_var = core.register_atom(AtomKind::Fluent(Stage(0), smcts_core::types::FluentId(0)));
    let _ = core.set_goal(vec![Lit::pos(g_var)]);
    let policy = CegarPolicy::phase1_hysteresis();
    let z_pos1 = [0.05f32; 24];
    let z_pos2 = [0.08f32; 24];
    let z_neg1 = [0.35f32; 24];
    let z_neg2 = [0.32f32; 24];
    let mut sym_ns = 0u64;

    for (attempt, wits) in [
        vec![(z_pos1, true), (z_neg1, false)],
        vec![(z_pos1, true), (z_pos2, true), (z_neg1, false)],
        vec![
            (z_pos1, true),
            (z_pos2, true),
            (z_neg1, false),
            (z_neg2, false),
        ],
    ]
    .into_iter()
    .enumerate()
    {
        let _ = core.poll_directive();
        let aid = ActionId(attempt as u16);
        core.register_atom(AtomKind::Action(Stage(0), aid));
        core.register_atom(AtomKind::Cell(cid));
        let _ = core
            .step(Observation::CandidateProposed {
                actions: vec![aid],
                cells: vec![cid],
                segment_fluents: Vec::new(),
                segment_actions: Vec::new(),
                goal_lits: vec![Lit::pos(g_var)],
                phase_key: smcts_core::registers::PhaseKey::from_bytes(&[attempt as u8], &[], &[]),
            })
            .expect("propose");
        let _ = handle_refutation_at_step(
            &mut core,
            &mut reg,
            AblationConfig::C2,
            &cell,
            Stage(0),
            &[aid],
            Some(0),
            &z_pos1,
            &z_neg1,
            true,
            policy,
            &wits,
            64,
            &mut sym_ns,
        )
        .expect("refute");
    }
    assert!(
        core.stats().cegar_splits >= 1,
        "CEGAR must split once 2nd negative witness arrives (got {})",
        core.stats().cegar_splits
    );

    // 2. Exact Zendo 1-step enumeration evaluates <= 91 actions deterministically in 1 pass
    let arch = NeuralArchConfig {
        input_dim: RICH_OBS_INPUT_DIM,
        hidden_dim: 16,
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: ACTION_DIM,
    };
    let ckpt = JepaCheckpoint::untrained_seeded(arch, 99);
    let backend = NeuralBackend::Cpu(&ckpt);
    let mut perf = NeuralPerfCounters::default();
    let z0 = [0.0f32; NEURAL_LATENT_DIM];
    let mu = ckpt.domain_mu_prior_cell(DOMAIN_ZENDO);
    let res = neural_cem_plan_ext(
        &NeuralCemPlanInput {
            backend: &backend,
            ensemble: &[],
            domain_id: DOMAIN_ZENDO,
            z_curr: &z0,
            mu_prior: &mu,
            goal_anchor: None,
            exclusions: &[],
            cfg: AblationConfig::B0,
            conformal_r: 0.0,
            annealed: false,
            control_mode: smcts_harness::config::ControlMode::Neural,
            hint_action: None,
            allowed_actions: None,
            denoiser_weight: 0.0,
            disagreement_threshold: 0.0,
            potential_shaping: false,
            budget: 64,
            horizon: 1,
            seed: 7,
        },
        &NeuralCemExtOpts {
            exact_enum: true,
            ..NeuralCemExtOpts::default()
        },
        &mut perf,
    )
    .expect("exact zendo enum");
    assert_eq!(res.evals, 91, "exact Zendo enum evaluates all 91 moves");

    // 3. Crafter Prefix & Receding modes run cleanly on rich 200D checkpoint with milestone diags
    let opts = NeuralRunOptions {
        exec_mode: ExecMode::Prefix,
        zendo_planner: ZendoPlannerMode::Exact,
        ..NeuralRunOptions::default()
    };
    let (recs, diags) = run_neural_crafter_with_diag(
        &backend,
        &[],
        CrafterTask::GatherWood,
        AblationConfig::C2,
        opts,
        64,
        40_005,
        &mut perf,
        None,
    )
    .expect("crafter prefix");
    assert!(!recs.is_empty());
    assert_eq!(recs.len(), diags.len());
}

#[test]
fn resolve_spindle_socket_respects_explicit_priority() {
    let explicit = PathBuf::from("/data/tmp/explicit-spindle.sock");
    assert_eq!(
        resolve_spindle_socket(Some(explicit.as_path())),
        Some(explicit)
    );
}
