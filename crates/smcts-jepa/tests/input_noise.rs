use smcts_jepa::{InputNoise, world_model::splitmix64};

const OBS: [f32; 200] = [0.5; 200];

fn strengths(noise: InputNoise, samples: usize) -> Vec<f32> {
    let mut rng = 7u64;
    (0..samples)
        .map(|_| {
            let mut out = Vec::new();
            noise.append(&OBS, &mut rng, &mut out);
            assert_eq!(out.len(), OBS.len());
            let ms = out.iter().map(|v| (v - 0.5).powi(2)).sum::<f32>() / OBS.len() as f32;
            ms.sqrt()
        })
        .collect()
}

/// The generator used before mixing existed. Runs without a mix must not change.
#[test]
fn without_a_mix_noise_is_unchanged() {
    let (mut a, mut b) = (99u64, 99u64);
    let mut now = Vec::new();
    InputNoise { std: 0.3, mix: 0.0 }.append(&OBS, &mut a, &mut now);
    let before: Vec<f32> = OBS
        .iter()
        .map(|&v| {
            b = splitmix64(b);
            let u1 = (((b >> 40) as f32) + 1.0) / 16_777_217.0;
            b = splitmix64(b);
            let u2 = ((b >> 40) as f32) / 16_777_216.0;
            let g = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos();
            v + g * 0.3
        })
        .collect();
    assert_eq!(now, before);
    assert_eq!(a, b);
}

#[test]
fn a_mix_keeps_clear_samples_and_varies_the_rest() {
    let s = strengths(InputNoise { std: 0.5, mix: 0.5 }, 2000);
    let clear = s.iter().filter(|&&x| x == 0.0).count();
    assert!((900..1100).contains(&clear), "{clear} clear of 2000");
    assert!(s.iter().filter(|&&x| x > 0.0 && x < 0.2).count() > 250);
    assert!(s.iter().filter(|&&x| x > 0.35).count() > 200);
    assert!(s.iter().all(|&x| x < 0.65));
}

#[test]
fn no_noise_draws_nothing() {
    let mut rng = 5u64;
    let mut out = Vec::new();
    InputNoise::NONE.append(&OBS, &mut rng, &mut out);
    assert_eq!((rng, &out[..]), (5, &OBS[..]));
}

#[test]
fn bad_settings_are_refused() {
    let refused = |std, mix| InputNoise { std, mix }.validate().is_err();
    assert!(refused(-0.1, 0.0) && refused(f32::NAN, 0.0));
    assert!(refused(0.5, 1.1) && refused(0.5, -0.1) && refused(0.0, 0.5));
    assert!(!refused(0.0, 0.0) && !refused(0.5, 0.0) && !refused(0.5, 0.5));
}

/// The setting must reach the trainer: same data and seed, only the mix differs.
#[cfg(feature = "neural-burn")]
#[test]
fn the_mix_reaches_the_trainer() {
    use smcts_jepa::OBS_INPUT_DIM;
    use smcts_jepa::neural_train::{
        NeuralTrainConfig, Phase1aTrainOpts, TrainSample, train_and_calibrate_phase1a,
    };
    let samples: Vec<TrainSample> = (0..64)
        .map(|i| {
            let obs: [f32; OBS_INPUT_DIM] =
                std::array::from_fn(|d| (i as f32 * 0.15 + d as f32 * 0.2).sin() * 0.5 + 0.5);
            TrainSample {
                obs,
                action: i % 17,
                next_obs: obs.map(|v| (v + 0.03).min(1.0)),
                reward: 0.1,
                progress: i as f32 / 64.0,
                feasible: true,
                delta_progress: 1.0 / 64.0,
                domain_id: 0,
            }
        })
        .collect();
    let meta: Vec<(u64, u16, u8)> = (0..64).map(|i| (i / 16, (i % 16) as u16, 0)).collect();
    let doms = [0u8; 8];
    let cfg = NeuralTrainConfig {
        epochs: 2,
        batch_size: 16,
        hidden_dim: 32,
        seed: 77,
        use_cuda: false,
        ..NeuralTrainConfig::default()
    };
    let train = |std: f32, mix: f32| {
        let opts = Phase1aTrainOpts {
            input_noise_std: std,
            input_noise_mix: mix,
            ..Phase1aTrainOpts::default()
        };
        let (fit, val, cal) = (&samples[..48], &samples[48..56], &samples[56..]);
        train_and_calibrate_phase1a(fit, &meta[..48], val, &doms, cal, &doms, &cfg, &opts)
    };
    let (_, every) = train(0.3, 0.0).expect("trains");
    let (_, again) = train(0.3, 0.0).expect("trains");
    let (_, mixed) = train(0.3, 0.5).expect("trains");
    assert_eq!(every.final_loss, again.final_loss);
    assert_ne!(every.final_loss, mixed.final_loss);
    assert_eq!((every.input_noise_mix, mixed.input_noise_mix), (0.0, 0.5));
    assert!(train(0.0, 0.5).is_err() && train(0.3, 1.5).is_err());
}
