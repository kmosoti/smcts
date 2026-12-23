use smcts_jepa::{
    ACTION_DIM, DOMAIN_CRAFTER, DOMAIN_ZENDO, ZENDO_MOVE_COUNT, compute_progress_weight,
    compute_step_sample_weight, domain_action_count, encode_action_vec,
};
use std::collections::BTreeSet;

#[test]
fn action_codec_is_canonical_and_injective_across_91_zendo_moves() {
    assert_eq!(domain_action_count(DOMAIN_CRAFTER), ACTION_DIM);
    assert_eq!(domain_action_count(DOMAIN_ZENDO), ZENDO_MOVE_COUNT);
    assert_eq!(ZENDO_MOVE_COUNT, 91);

    let mut seen_crafter = BTreeSet::new();
    for a in 0..ACTION_DIM {
        let v = encode_action_vec(DOMAIN_CRAFTER, a);
        let key: Vec<u32> = v.iter().map(|x| x.to_bits()).collect();
        assert!(seen_crafter.insert(key), "crafter collision at {a}");
    }
    let mut seen_zendo = BTreeSet::new();
    for m in 0..ZENDO_MOVE_COUNT {
        let v = encode_action_vec(DOMAIN_ZENDO, m);
        assert!(v.iter().all(|x| x.is_finite()));
        let key: Vec<u32> = v.iter().map(|x| x.to_bits()).collect();
        assert!(seen_zendo.insert(key), "zendo collision at {m}");
    }
    assert_eq!(seen_zendo.len(), 91);
}

#[test]
fn step_sample_weight_gives_unit_weight_for_zero_delta_progress() {
    assert!(
        (compute_step_sample_weight(DOMAIN_CRAFTER, 1, true, 0.0, 4.0, 3.0) - 1.0).abs() < 1e-6
    );
    assert!(compute_step_sample_weight(DOMAIN_CRAFTER, 1, true, 0.5, 4.0, 3.0) > 1.0);
    assert!(compute_step_sample_weight(DOMAIN_CRAFTER, 9, true, 0.0, 4.0, 3.0) > 1.0);
    assert!((compute_progress_weight(0.0, 0.0, 4.0) - 1.0).abs() < 1e-6);
}

#[cfg(feature = "neural-burn")]
#[test]
fn rollout_window_sampler_covers_at_least_95_percent_and_two_sided_radial_loss() {
    use burn::prelude::{Device, Tensor};
    use smcts_jepa::neural_loss::radial_chi_sq_tail_loss;
    use smcts_jepa::train_rollout::{RolloutWindowSampler, build_rollout_sequences};

    let mut meta = Vec::new();
    let mut seeds = Vec::new();
    for ep in 0..10u64 {
        for step in 0..12u16 {
            meta.push((ep, step, (ep % 2) as u8));
            seeds.push(1000 + ep);
        }
    }
    let seqs = build_rollout_sequences(&meta, 5);
    assert!(!seqs.is_empty());
    let mut rng = 42u64;
    let mut sampler = RolloutWindowSampler::new(seqs.len(), &mut rng);
    let total_draws = (seqs.len() * 2).div_ceil(16);
    for _ in 0..total_draws {
        let _ = sampler.draw(16, &seqs, &meta, &seeds, &mut rng);
    }
    let (total, used, cov, eps, maps) = sampler.coverage_stats();
    assert_eq!(total, seqs.len());
    assert!(
        cov >= 0.95,
        "expected >= 95% rollout window coverage, got {used}/{total} ({cov})"
    );
    assert_eq!(eps, 10);
    assert_eq!(maps, 10);

    // Verify two-sided radial loss penalizes BOTH under-norm and over-norm latents.
    let dev = Device::default();
    let small = Tensor::<2>::zeros([2, 16], &dev);
    let big = Tensor::<2>::full([2, 16], 4.0, &dev);
    let l_small: f32 = radial_chi_sq_tail_loss(small, 16).into_scalar();
    let l_big: f32 = radial_chi_sq_tail_loss(big, 16).into_scalar();
    assert!(
        l_small > 0.5,
        "collapsed latent must incur radial penalty: {l_small}"
    );
    assert!(
        l_big > 10.0,
        "exploding latent must incur radial penalty: {l_big}"
    );
}
