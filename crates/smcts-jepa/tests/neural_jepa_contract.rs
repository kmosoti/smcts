use smcts_jepa::LATENT_DIM;
use smcts_jepa::checkpoint::{
    ACTION_DIM, DenseWeights, JepaCheckpoint, NEURAL_CKPT_SCHEMA, NEURAL_LATENT_DIM,
    NeuralArchConfig, NormWeights, OBS_INPUT_DIM, SigRegNormStats, fit_orthogonal_projector,
    pack_obs_input, sigreg_diagnostics_from_latents,
};

#[test]
fn sigreg_diagnostics_distinguishes_gaussian_from_collapsed_latents() {
    let collapsed = vec![[0.25f32; NEURAL_LATENT_DIM]; 128];
    let st_col = sigreg_diagnostics_from_latents(&collapsed, 7);
    assert!(st_col.epps_pulley_stat.is_finite());
    assert!(
        st_col.epps_pulley_stat > 0.05,
        "collapsed latents must have high Epps-Pulley divergence, got {}",
        st_col.epps_pulley_stat
    );

    // Box-Muller isotropic N(0, I_64) samples.
    let mut state = 0x1234_5678_9abc_def0u64;
    let mut next_u = || -> f32 {
        state = smcts_jepa::splitmix64(state);
        ((state >> 40) as f32 + 1.0) / 16_777_217.0
    };
    let mut gauss = Vec::with_capacity(256);
    for _ in 0..256 {
        let mut v = [0.0f32; NEURAL_LATENT_DIM];
        for chunk in v.as_chunks_mut::<2>().0 {
            let u1 = next_u().max(1e-6);
            let u2 = next_u();
            let r = (-2.0 * u1.ln()).sqrt();
            let theta = 2.0 * std::f32::consts::PI * u2;
            chunk[0] = r * theta.cos();
            chunk[1] = r * theta.sin();
        }
        gauss.push(v);
    }
    let st_g = sigreg_diagnostics_from_latents(&gauss, 7);
    assert!(st_g.mean_norm > 5.0 && st_g.mean_norm < 10.5);
    assert!(
        st_g.epps_pulley_stat < st_col.epps_pulley_stat * 0.25,
        "Gaussian EP={} should be far below collapsed EP={}",
        st_g.epps_pulley_stat,
        st_col.epps_pulley_stat
    );
}

#[test]
fn orthogonal_projector_maps_neural_latents_into_unit_cell_space() {
    let mut latents = Vec::with_capacity(64);
    for i in 0..64 {
        let mut v = [0.0f32; NEURAL_LATENT_DIM];
        for (d, slot) in v.iter_mut().enumerate() {
            *slot = (((i * 17 + d * 31) % 97) as f32 / 48.0) - 1.0;
        }
        latents.push(v);
    }
    let (w, lo, hi) = fit_orthogonal_projector(&latents, 42);
    assert_eq!(w.len(), LATENT_DIM * NEURAL_LATENT_DIM);

    let arch = NeuralArchConfig {
        input_dim: OBS_INPUT_DIM,
        hidden_dim: 16,
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: ACTION_DIM,
    };
    let mk_lin = |r: usize, c: usize| DenseWeights {
        rows: r,
        cols: c,
        weight: vec![0.01; r * c],
        bias: vec![0.0; c],
    };
    let mk_ln = |d: usize| NormWeights {
        gamma: vec![1.0; d],
        beta: vec![0.0; d],
    };
    let ckpt = JepaCheckpoint {
        schema: NEURAL_CKPT_SCHEMA.to_string(),
        arch,
        enc1: mk_lin(OBS_INPUT_DIM, 16),
        ln1: mk_ln(16),
        enc2: mk_lin(16, 16),
        ln2: mk_ln(16),
        enc_out: mk_lin(16, NEURAL_LATENT_DIM),
        pred1: mk_lin(NEURAL_LATENT_DIM + ACTION_DIM, 16),
        pln1: mk_ln(16),
        pred2: mk_lin(16, 16),
        pln2: mk_ln(16),
        pred_out: mk_lin(16, NEURAL_LATENT_DIM),
        head_rf: mk_lin(NEURAL_LATENT_DIM, 2),
        proj_w: w,
        proj_lo: lo,
        proj_hi: hi,
        d_cal_quantile: 0.12,
        d_cal_residuals_count: 100,
        sigreg_stats: SigRegNormStats {
            mean_norm: 8.0,
            std_norm: 0.7,
            p95_norm: 9.2,
            p99_norm: 9.8,
            epps_pulley_stat: 0.01,
        },
        d_cal_linf_quantile: 0.06,
        core_mode: "isolated".to_string(),
        rollout_horizon: 1,
        input_noise_std: 0.0,
        denoiser_weight: 0.0,
        seed: 2026,
        feas_temperature: 1.0,
        denoiser_head: None,
        film_params: None,
        ext: None,
    };
    fn assert_serde<T: serde::Serialize + for<'de> serde::Deserialize<'de>>(_: &T) {}
    assert_serde(&ckpt);
    ckpt.validate().expect("checkpoint validates");
    let roundtrip = ckpt.clone();
    roundtrip.validate().expect("roundtrip validates");

    let obs = pack_obs_input(&[0.5; LATENT_DIM], &[1u8; 25]);
    let z = roundtrip.encode_cpu(&obs);
    let cell_pt = roundtrip.project_to_cell(&z);
    assert!(
        cell_pt
            .iter()
            .all(|v| v.is_finite() && (0.0..=1.0).contains(v))
    );
    let pred = roundtrip.predict_step_cpu(&z, 3);
    assert!(pred.z_next.iter().all(|v| v.is_finite()));
    assert!(pred.reward.is_finite() && pred.feasibility_prob.is_finite());
}

#[cfg(feature = "neural-burn")]
#[test]
fn burn_jepa_training_reduces_loss_and_matches_cpu_checkpoint() {
    use smcts_jepa::neural_train::{NeuralTrainConfig, TrainSample, train_and_calibrate};

    let mut samples = Vec::with_capacity(96);
    for i in 0..96usize {
        let mut obs = [0.0f32; OBS_INPUT_DIM];
        let mut next_obs = [0.0f32; OBS_INPUT_DIM];
        let phase = (i as f32) * 0.13;
        for d in 0..OBS_INPUT_DIM {
            obs[d] = ((phase + d as f32 * 0.21).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            next_obs[d] = (obs[d] + 0.05 * ((i % 5) as f32 - 2.0)).clamp(0.0, 1.0);
        }
        samples.push(TrainSample {
            obs,
            action: i % ACTION_DIM,
            next_obs,
            reward: if i.is_multiple_of(4) { -0.25 } else { 0.15 },
            progress: (i as f32) / 96.0,
            feasible: !i.is_multiple_of(4),
            delta_progress: 1.0 / 96.0,
            domain_id: (i % 2) as u8,
        });
    }

    let cfg = NeuralTrainConfig {
        epochs: 6,
        batch_size: 32,
        lr: 3e-3,
        weight_decay: 1e-4,
        lambda_sigreg: 0.1,
        lambda_prog: 0.25,
        lambda_rf: 0.2,
        hidden_dim: 64,
        seed: 2026,
        use_cuda: false,
    };
    let (ckpt, report) =
        train_and_calibrate(&samples[..64], &samples[64..80], &samples[80..], &cfg)
            .expect("burn train_and_calibrate");
    ckpt.validate().expect("trained ckpt valid");
    assert!(report.final_loss.is_finite() && report.initial_loss.is_finite());
    assert!(
        report.final_loss < report.initial_loss,
        "loss must decrease: init={} final={}",
        report.initial_loss,
        report.final_loss
    );
    assert!(report.d_cal_quantile.is_finite() && report.d_cal_quantile >= 0.0);
    assert_eq!(report.d_cal_residuals_count, 16);

    // Check CPU forward parity against Burn Flex forward.
    let z_cpu = ckpt.encode_cpu(&samples[0].obs);
    let z_burn = smcts_jepa::neural_burn::encode_single_burn(&ckpt, &samples[0].obs, false)
        .expect("burn encode");
    let max_diff = z_cpu
        .iter()
        .zip(z_burn.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    assert!(
        max_diff < 1e-3,
        "Burn vs CPU checkpoint parity drift too large: {max_diff}"
    );
}
