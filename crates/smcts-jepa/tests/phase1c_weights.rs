use smcts_jepa::core_mode::{DOMAIN_CRAFTER, DOMAIN_ZENDO, policy_rare_weight};

#[test]
fn policy_rare_weight_prioritizes_late_tech_crafting_and_zendo_submit() {
    assert_eq!(policy_rare_weight(DOMAIN_CRAFTER, 13, 0.0, 0.0), 1.0);
    assert_eq!(policy_rare_weight(DOMAIN_CRAFTER, 13, 0.0, f32::NAN), 1.0);
    let w_walk = policy_rare_weight(DOMAIN_CRAFTER, 1, 0.0, 4.0);
    let w_table = policy_rare_weight(DOMAIN_CRAFTER, 8, 0.0, 4.0);
    let w_iron = policy_rare_weight(DOMAIN_CRAFTER, 13, 0.0, 4.0);
    let w_furn = policy_rare_weight(DOMAIN_CRAFTER, 9, 0.0, 4.0);
    let w_z_koan = policy_rare_weight(DOMAIN_ZENDO, 5, 0.0, 4.0);
    let w_z_sub = policy_rare_weight(DOMAIN_ZENDO, 30, 0.0, 4.0);
    assert_eq!(w_walk, 1.0);
    assert!(w_table > w_walk);
    assert!(w_iron > w_table && w_furn == w_iron);
    assert_eq!(w_z_koan, 1.0);
    assert!(w_z_sub > w_z_koan);
}

#[cfg(feature = "neural-burn")]
#[test]
fn weighted_policy_and_value_training_produces_finite_checkpoint() {
    use smcts_jepa::CoreMode;
    use smcts_jepa::RICH_OBS_INPUT_DIM;
    use smcts_jepa::neural_train::{
        NeuralTrainConfig, Phase1aTrainOpts, Phase1bTrainOpts, RichTrainSample,
        train_and_calibrate_rich,
    };

    let mut samples = Vec::new();
    let mut meta = Vec::new();
    let mut seeds = Vec::new();
    for ep in 0..4u64 {
        let dom = if ep % 2 == 0 {
            DOMAIN_CRAFTER
        } else {
            DOMAIN_ZENDO
        };
        for st in 0..4u16 {
            let mut obs = vec![0.0f32; RICH_OBS_INPUT_DIM];
            obs[0] = (ep as f32) / 4.0;
            obs[1] = f32::from(st) / 4.0;
            let action = if dom == DOMAIN_CRAFTER {
                if st == 3 { 13 } else { usize::from(st) + 1 }
            } else if st == 3 {
                30
            } else {
                usize::from(st)
            };
            samples.push(RichTrainSample {
                obs: obs.clone(),
                action,
                next_obs: obs,
                reward: if st == 3 { 1.0 } else { 0.05 },
                progress: f32::from(st + 1) / 4.0,
                feasible: true,
                delta_progress: 0.25,
                domain_id: dom,
                mc_return: 0.25 * f32::from(st + 1),
                next_mc_return: 0.25 * f32::from(st),
                has_value_target: true,
                teacher_action: Some(action),
            });
            meta.push((ep, st, dom));
            seeds.push(50_000 + ep);
        }
    }
    let doms: Vec<u8> = meta.iter().map(|&(_, _, d)| d).collect();
    let cfg = NeuralTrainConfig {
        epochs: 2,
        batch_size: 8,
        hidden_dim: 24,
        lr: 1e-3,
        seed: 88,
        use_cuda: false,
        ..NeuralTrainConfig::default()
    };
    let opts = Phase1aTrainOpts {
        rollout_horizon: 2,
        core_mode: CoreMode::Modulated,
        policy_rare_boost: 4.0,
        ..Phase1aTrainOpts::default()
    };
    let ext = Phase1bTrainOpts {
        input_dim: RICH_OBS_INPUT_DIM,
        use_action_rf: true,
        use_film_norm: true,
        use_bce_feas: true,
        neg_feas_weight: 2.0,
        lambda_value: 1.5,
        lambda_policy: 1.5,
        lambda_moment: 1.0,
        ema_decay: 0.99,
        cosine_lr: true,
        grad_clip_norm: 1.0,
        rollout_batch: 4,
    };
    let (ckpt, rep) = train_and_calibrate_rich(
        &samples, &meta, &seeds, &samples, &doms, &samples, &doms, &cfg, &opts, &ext,
    )
    .expect("weighted training succeeds");
    assert!(rep.final_loss.is_finite());
    assert!(ckpt.ext.as_ref().is_some_and(|e| e.head_policy.is_some()));
}
