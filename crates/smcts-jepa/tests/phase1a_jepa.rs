use smcts_jepa::{
    CoreMode, CoreModulationWeights, DOMAIN_CRAFTER, DOMAIN_ZENDO, EnergyConfig, ExclusionBox,
    JepaCheckpoint, LATENT_DIM, NEURAL_LATENT_DIM, NeuralArchConfig, OBS_INPUT_DIM,
    dist_box_padded, fit_feasibility_temperature, fit_pca_projector, point_in_exclusion_padded,
    split_conformal_quantile_slice,
};

#[test]
fn dist_box_padded_does_not_double_pad_conformal_margin() {
    let b = ExclusionBox::new([0.4; LATENT_DIM], [0.6; LATENT_DIM], 0.1);
    let mut z = [0.5; LATENT_DIM];
    z[0] = 0.75; // 0.15 beyond box edge: outside max(0.1, 0.1)=0.1, inside sum 0.1+0.1=0.2
    let d = dist_box_padded(&z, &b, 0.1);
    assert!(
        (d - 0.05).abs() < 1e-5,
        "expected single pad max(0.1, 0.1)=0.1 => dist 0.05, got {d}"
    );
    assert!(!point_in_exclusion_padded(&z, &b, 0.0));
    let mut z_in = [0.5; LATENT_DIM];
    z_in[0] = 0.68;
    assert!(point_in_exclusion_padded(&z_in, &b, 0.0));
}

#[test]
fn fit_pca_projector_returns_orthonormal_rows_and_unit_bounds() {
    let mut latents = Vec::with_capacity(64);
    for i in 0..64 {
        let mut v = [0.0f32; NEURAL_LATENT_DIM];
        for (d, slot) in v.iter_mut().enumerate() {
            let phase = (i as f32) * 0.21 + (d as f32) * 0.37;
            *slot = phase.sin() * (1.0 + (d % 5) as f32);
        }
        latents.push(v);
    }
    let (w, lo, hi) = fit_pca_projector(&latents, 7);
    assert_eq!(w.len(), LATENT_DIM * NEURAL_LATENT_DIM);
    for r1 in 0..LATENT_DIM {
        let row1 = &w[r1 * NEURAL_LATENT_DIM..(r1 + 1) * NEURAL_LATENT_DIM];
        let norm2: f32 = row1.iter().map(|x| x * x).sum();
        assert!((norm2 - 1.0).abs() < 1e-3, "row {r1} norm^2={norm2}");
        for r2 in (r1 + 1)..LATENT_DIM {
            let row2 = &w[r2 * NEURAL_LATENT_DIM..(r2 + 1) * NEURAL_LATENT_DIM];
            let dot: f32 = row1.iter().zip(row2.iter()).map(|(a, b)| a * b).sum();
            assert!(dot.abs() < 1e-2, "rows {r1}/{r2} not orthogonal: {dot}");
        }
        assert!(hi[r1] >= lo[r1]);
    }
}

#[test]
fn core_modulation_weights_differentiate_domains_deterministically() {
    assert_eq!(CoreMode::parse("modulated"), Some(CoreMode::Modulated));
    assert_eq!(CoreMode::parse("isolated"), Some(CoreMode::Isolated));
    let m = CoreModulationWeights::init_seeded(NEURAL_LATENT_DIM, 42);
    m.validate(NEURAL_LATENT_DIM).expect("valid film weights");
    let z = [0.3f32; NEURAL_LATENT_DIM];
    let z_c = m.apply_cpu(&z, DOMAIN_CRAFTER);
    let z_z = m.apply_cpu(&z, DOMAIN_ZENDO);
    assert_eq!(z_c, m.apply_cpu(&z, DOMAIN_CRAFTER));
    assert_ne!(z_c, z_z);
}

#[test]
fn untrained_checkpoint_and_calibration_helpers_work() {
    let arch = NeuralArchConfig {
        input_dim: OBS_INPUT_DIM,
        hidden_dim: 16,
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: 17,
    };
    let c1 = JepaCheckpoint::untrained_seeded(arch, 99);
    let c2 = JepaCheckpoint::untrained_seeded(arch, 99);
    let c3 = JepaCheckpoint::untrained_seeded(arch, 100);
    c1.validate().expect("valid untrained");
    assert_eq!(c1.enc1.weight, c2.enc1.weight);
    assert_ne!(c1.enc1.weight, c3.enc1.weight);
    assert!(c1.effective_linf_quantile() > 0.0);

    let q = split_conformal_quantile_slice(&[0.1, 0.2, 0.3, 0.4, 0.5], 0.1, 1);
    assert!((q - 0.5).abs() < 1e-6);
    let temp = fit_feasibility_temperature(&[6.0, -6.0, 5.0, -5.0], &[true, false, true, false]);
    assert!(temp > 0.0 && temp.is_finite());

    let _ = EnergyConfig::grounded_default();
}

#[cfg(feature = "neural-burn")]
#[test]
fn burn_multistep_rollout_and_film_mode_reduce_loss() {
    use smcts_jepa::neural_train::{
        NeuralTrainConfig, Phase1aTrainOpts, TrainSample, train_and_calibrate_phase1a,
    };

    let mut samples = Vec::with_capacity(64);
    let mut meta = Vec::with_capacity(64);
    for i in 0..64usize {
        let mut obs = [0.0f32; OBS_INPUT_DIM];
        let mut nxt = [0.0f32; OBS_INPUT_DIM];
        for d in 0..OBS_INPUT_DIM {
            obs[d] = ((i as f32 * 0.15 + d as f32 * 0.2).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            nxt[d] = (obs[d] + 0.03).clamp(0.0, 1.0);
        }
        samples.push(TrainSample {
            obs,
            action: i % 17,
            next_obs: nxt,
            reward: 0.1,
            progress: (i as f32) / 64.0,
            feasible: true,
            delta_progress: 1.0 / 64.0,
            domain_id: (i % 2) as u8,
        });
        meta.push(((i / 16) as u64, (i % 16) as u16, (i % 2) as u8));
    }
    let cfg = NeuralTrainConfig {
        epochs: 4,
        batch_size: 16,
        lr: 3e-3,
        hidden_dim: 32,
        seed: 77,
        use_cuda: false,
        ..NeuralTrainConfig::default()
    };
    let opts = Phase1aTrainOpts {
        rollout_horizon: 5,
        input_noise_std: 0.02,
        lambda_denoiser: 0.1,
        lambda_radial_tail: 0.05,
        core_mode: CoreMode::Modulated,
        ..Phase1aTrainOpts::default()
    };
    let doms: Vec<u8> = meta.iter().map(|&(_, _, d)| d).collect();
    let (ckpt, rep) = train_and_calibrate_phase1a(
        &samples[..48],
        &meta[..48],
        &samples[48..56],
        &doms[48..56],
        &samples[56..],
        &doms[56..],
        &cfg,
        &opts,
    )
    .expect("phase1a burn train");
    ckpt.validate().expect("ckpt valid");
    assert_eq!(ckpt.core_mode, "modulated");
    assert!(ckpt.film_params.is_some());
    assert!(ckpt.denoiser_head.is_some());
    assert!(ckpt.d_cal_linf_quantile.is_finite());
    assert!(rep.final_loss < rep.initial_loss);
}

#[cfg(feature = "neural-burn")]
#[test]
fn build_rollout_sequences_deduplicates_repeated_steps() {
    let meta = vec![
        (1u64, 0u16, 0u8),
        (1, 0, 0),
        (1, 1, 0),
        (1, 1, 0),
        (1, 2, 0),
        (1, 3, 0),
        (1, 4, 0),
    ];
    let seqs = smcts_jepa::train_rollout::build_rollout_sequences(&meta, 5);
    assert_eq!(seqs.len(), 1);
    assert_eq!(seqs[0].len(), 5);
}
