use smcts_jepa::checkpoint::{DenseWeights, NormWeights};
use smcts_jepa::core_mode::{CoreModulationWeights, DOMAIN_CRAFTER, DOMAIN_ZENDO};
use smcts_jepa::ext_weights::{JepaExtWeights, apply_film_norm_cpu};
use smcts_jepa::{
    ACTION_DIM, JepaCheckpoint, LATENT_DIM, NEURAL_LATENT_DIM, NeuralArchConfig, RICH_AUX_DIM,
    RICH_OBS_INPUT_DIM, RICH_PATCH_DIM, pack_obs_for_dim, pack_obs_rich_crafter,
    pack_obs_rich_zendo,
};

#[test]
fn rich_obs_crafter_and_zendo_pack_exact_unaliased_dims() {
    let base = [0.25f32; LATENT_DIM];
    let mut aux = [0.0f32; RICH_AUX_DIM];
    aux[0] = 0.5;
    aux[31] = 1.0;
    let mut patch = [0u8; 25];
    patch[6] = 2; // inner 3x3 cell 0 -> Tree (class 2)
    patch[12] = 6; // inner 3x3 center (cell 4) -> Table (class 6)
    patch[0] = 12; // outer ring cell 0 -> Path (walkable)
    patch[1] = 3; // outer ring cell 1 -> Stone (not walkable)

    let c = pack_obs_rich_crafter(&base, &aux, &patch, [1.0, 0.0]);
    assert_eq!(c.len(), RICH_OBS_INPUT_DIM);
    assert!(c.iter().all(|v| v.is_finite()));
    assert!((c[LATENT_DIM] - 0.5).abs() < 1e-6);
    assert!((c[LATENT_DIM + 31] - 1.0).abs() < 1e-6);
    let pbase = LATENT_DIM + RICH_AUX_DIM;
    assert_eq!(c[pbase + 2], 1.0);
    assert_eq!(c[pbase + 4 * 14 + 6], 1.0);
    assert_eq!(c[pbase + 9 * 14], 1.0);
    assert_eq!(c[pbase + 9 * 14 + 1], 0.0);
    assert_eq!(c[RICH_OBS_INPUT_DIM - 2], 1.0);
    assert_eq!(c[RICH_OBS_INPUT_DIM - 1], 0.0);

    let mut slots = [0.0f32; RICH_PATCH_DIM];
    slots[0] = 1.0;
    slots[1] = -1.0;
    let z = pack_obs_rich_zendo(&base, &aux, &slots);
    assert_eq!(z.len(), RICH_OBS_INPUT_DIM);
    assert_eq!(z[pbase], 1.0);
    assert_eq!(z[pbase + 1], -1.0);

    let packed_rich = pack_obs_for_dim(RICH_OBS_INPUT_DIM, &base, &patch, Some(&c));
    assert_eq!(packed_rich.len(), RICH_OBS_INPUT_DIM);
    let packed_legacy = pack_obs_for_dim(49, &base, &patch, Some(&c));
    assert_eq!(packed_legacy.len(), 49);
}

#[test]
fn normalized_film_remains_bounded_over_h5_rollout() {
    let d = NEURAL_LATENT_DIM;
    let w = CoreModulationWeights {
        latent_dim: d,
        domain_gamma: vec![5.0; 2 * d],
        domain_beta: vec![4.0; 2 * d],
        gate_w: DenseWeights {
            rows: d,
            cols: d,
            weight: vec![0.35; d * d],
            bias: vec![1.0; d],
        },
        value_w: DenseWeights {
            rows: d,
            cols: d,
            weight: vec![0.5; d * d],
            bias: vec![2.0; d],
        },
    };
    let mut z = vec![2.0f32; d];
    for _ in 0..5 {
        z = apply_film_norm_cpu(&w, &z, DOMAIN_CRAFTER);
        assert!(z.iter().all(|v| v.is_finite()));
        let norm: f32 = z.iter().map(|&v| v * v).sum::<f32>().sqrt();
        assert!(norm < 250.0, "normalized FiLM exploded: norm={norm}");
    }
    let ext = JepaExtWeights {
        pred_film: Some(w),
        film_norm: true,
        mu_prior_crafter: vec![0.2; d],
        mu_prior_zendo: vec![-0.3; d],
        has_domain_mu_prior: true,
        ..JepaExtWeights::default()
    };
    let arch = NeuralArchConfig {
        input_dim: RICH_OBS_INPUT_DIM,
        hidden_dim: 16,
        latent_dim: d,
        action_dim: ACTION_DIM,
    };
    ext.validate(arch).expect("ext weights validate");
    let _ = NormWeights {
        gamma: vec![1.0; 16],
        beta: vec![0.0; 16],
    };
    let ckpt = JepaCheckpoint::untrained_seeded(arch, 42);
    assert_eq!(ckpt.arch.input_dim, RICH_OBS_INPUT_DIM);
    let mu_c = ckpt.domain_mu_prior_cell(DOMAIN_CRAFTER);
    let mu_z = ckpt.domain_mu_prior_cell(DOMAIN_ZENDO);
    assert!(mu_c.iter().all(|v| v.is_finite()));
    assert!(mu_z.iter().all(|v| v.is_finite()));
}

#[cfg(feature = "neural-burn")]
fn roc_auc_quadratic_ref(scores: &[(f32, bool)]) -> Option<f32> {
    let pos: Vec<f32> = scores.iter().filter(|x| x.1).map(|x| x.0).collect();
    let neg: Vec<f32> = scores.iter().filter(|x| !x.1).map(|x| x.0).collect();
    if pos.is_empty() || neg.is_empty() {
        return None;
    }
    let mut wins = 0.0f64;
    for &p in &pos {
        for &n in &neg {
            if p > n {
                wins += 1.0;
            } else if (p - n).abs() < 1e-12 {
                wins += 0.5;
            }
        }
    }
    Some((wins / (pos.len() * neg.len()) as f64) as f32)
}

#[cfg(feature = "neural-burn")]
#[test]
fn roc_auc_fast_matches_quadratic_reference_with_ties() {
    use smcts_jepa::train_metrics::roc_auc_fast;
    let cases = [
        vec![(0.1, false), (0.2, false), (0.8, true), (0.9, true)],
        vec![
            (0.5, false),
            (0.5, true),
            (0.2, false),
            (0.5, true),
            (0.9, true),
            (0.2, true),
            (0.7, false),
        ],
        vec![(0.3, true), (0.3, false), (0.3, true)],
    ];
    for case in cases {
        let fast = roc_auc_fast(&case).expect("fast auc");
        let slow = roc_auc_quadratic_ref(&case).expect("ref auc");
        assert!(
            (fast - slow).abs() < 1e-6,
            "roc_auc_fast={fast} != ref={slow}"
        );
    }
    assert!(roc_auc_fast(&[(0.5, true), (0.6, true)]).is_none());
    assert!(roc_auc_fast(&[(0.5, false)]).is_none());
}

#[cfg(feature = "neural-burn")]
#[test]
fn burn_rich_training_value_policy_action_rf_and_rollout_parity() {
    use smcts_jepa::CoreMode;
    use smcts_jepa::neural_runtime::NeuralBurnRuntime;
    use smcts_jepa::neural_train::{
        NeuralTrainConfig, Phase1aTrainOpts, Phase1bTrainOpts, RichTrainSample,
        train_and_calibrate_rich,
    };

    let mut samples = Vec::new();
    let mut meta = Vec::new();
    let mut seeds = Vec::new();
    for ep in 0..8u64 {
        let dom = if ep % 2 == 0 {
            DOMAIN_CRAFTER
        } else {
            DOMAIN_ZENDO
        };
        for st in 0..4u16 {
            let mut obs = vec![0.0f32; RICH_OBS_INPUT_DIM];
            let mut next_obs = vec![0.0f32; RICH_OBS_INPUT_DIM];
            obs[0] = (ep as f32) / 8.0;
            obs[1] = f32::from(st) / 4.0;
            next_obs[0] = obs[0];
            next_obs[1] = f32::from(st + 1) / 4.0;
            let feasible = st != 3;
            let action = if dom == DOMAIN_CRAFTER {
                usize::from(st)
            } else {
                25 + usize::from(st)
            };
            samples.push(RichTrainSample {
                obs,
                action,
                next_obs,
                reward: if feasible { 0.3 } else { -0.35 },
                progress: f32::from(st + 1) / 4.0,
                feasible,
                delta_progress: 0.25,
                domain_id: dom,
                mc_return: 0.5 - 0.1 * f32::from(st),
                next_mc_return: 0.4 - 0.1 * f32::from(st),
                has_value_target: true,
                teacher_action: Some(action),
            });
            meta.push((ep, st, dom));
            seeds.push(40_000 + ep);
        }
    }
    let doms: Vec<u8> = meta.iter().map(|&(_, _, d)| d).collect();
    let cfg = NeuralTrainConfig {
        epochs: 2,
        batch_size: 8,
        hidden_dim: 32,
        lr: 1e-3,
        seed: 77,
        use_cuda: false,
        ..NeuralTrainConfig::default()
    };
    let opts = Phase1aTrainOpts {
        rollout_horizon: 2,
        core_mode: CoreMode::Modulated,
        ..Phase1aTrainOpts::default()
    };
    let ext = Phase1bTrainOpts {
        input_dim: RICH_OBS_INPUT_DIM,
        use_action_rf: true,
        use_film_norm: true,
        use_bce_feas: true,
        neg_feas_weight: 2.0,
        lambda_value: 1.0,
        lambda_policy: 0.5,
        lambda_moment: 0.2,
        ema_decay: 0.99,
        cosine_lr: true,
        grad_clip_norm: 1.0,
        rollout_batch: 4,
    };
    let (ckpt, report) = train_and_calibrate_rich(
        &samples, &meta, &seeds, &samples, &doms, &samples, &doms, &cfg, &opts, &ext,
    )
    .expect("rich training succeeds");

    assert!(report.final_loss.is_finite());
    assert_eq!(ckpt.arch.input_dim, RICH_OBS_INPUT_DIM);
    let ext_w = ckpt.ext.as_ref().expect("ext weights exported");
    assert!(ext_w.pred_film.is_some());
    assert!(ext_w.film_norm);
    assert!(ext_w.head_rf_action.is_some());
    assert!(ext_w.head_value.is_some());
    assert!(ext_w.head_policy.is_some());
    assert!(ext_w.has_domain_mu_prior);

    let rt = NeuralBurnRuntime::from_checkpoint(&ckpt, false).expect("burn runtime");
    let z_cpu = ckpt.encode_cpu_slice(&samples[0].obs, DOMAIN_CRAFTER);
    let z_rt = rt
        .encode_single_slice(&samples[0].obs, DOMAIN_CRAFTER)
        .expect("rt encode");
    for (a, b) in z_cpu.iter().zip(z_rt.iter()) {
        assert!((a - b).abs() < 1e-3, "enc mismatch: {a} vs {b}");
    }

    let pol_cpu = ckpt
        .predict_policy_cpu(&z_cpu, DOMAIN_CRAFTER)
        .expect("cpu pol");
    let pol_rt = rt
        .predict_policy_domain(&z_cpu, DOMAIN_CRAFTER)
        .expect("rt pol")
        .expect("some pol");
    assert_eq!(pol_cpu.len(), smcts_jepa::CRAFTER_ACTION_COUNT);
    for (a, b) in pol_cpu.iter().zip(pol_rt.iter()) {
        assert!((a - b).abs() < 1e-3, "pol mismatch: {a} vs {b}");
    }

    let seqs = vec![vec![0, 1, 2], vec![3, 4, 0]];
    let gpu_ro = rt
        .rollout_cem_gpu(&z_cpu, &seqs, DOMAIN_CRAFTER, 25.0)
        .expect("rollout_cem_gpu");
    for (si, seq) in seqs.iter().enumerate() {
        let mut zc = z_cpu;
        let mut r_acc = 0.0f32;
        let mut min_f = 1.0f32;
        let mut val_last = 0.0f32;
        for &act in seq {
            let st = ckpt.predict_step_cpu_domain(&zc, act, DOMAIN_CRAFTER);
            zc = st.z_next;
            r_acc += st.reward + 0.2 * st.progress_readout;
            min_f = min_f.min(st.feasibility_prob);
            val_last = st.value;
        }
        assert!((gpu_ro.rew_sums[si] - r_acc).abs() < 5e-3);
        assert!((gpu_ro.min_feas[si] - min_f).abs() < 5e-3);
        assert!((gpu_ro.value_end[si] - val_last).abs() < 5e-3);
        for (a, b) in gpu_ro.z_end[si].iter().zip(zc.iter()) {
            assert!((a - b).abs() < 5e-3, "rollout cpu z mismatch: {a} vs {b}");
        }
        let mut zb = z_cpu;
        for &act in seq {
            let out = rt
                .predict_batch_domain(&[zb], &[act], DOMAIN_CRAFTER)
                .expect("rt step");
            zb = out[0].z_next;
        }
        for (a, b) in gpu_ro.z_end[si].iter().zip(zb.iter()) {
            assert!((a - b).abs() < 1e-5, "rollout burn z mismatch: {a} vs {b}");
        }
    }
}
