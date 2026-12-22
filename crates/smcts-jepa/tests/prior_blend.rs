use smcts_jepa::{EnergyConfig, LATENT_DIM, blend_prior_anchor, evaluate_energy};

#[test]
fn prior_anchor_blend_respects_endpoints_and_preserves_i5_energy() {
    let global = [0.0f32; LATENT_DIM];
    let subgoal = [0.8f32; LATENT_DIM];

    let b0 = blend_prior_anchor(&global, Some(&subgoal), 0.0);
    let b50 = blend_prior_anchor(&global, Some(&subgoal), 0.5);
    let b100 = blend_prior_anchor(&global, Some(&subgoal), 1.0);
    let b_none = blend_prior_anchor(&global, None, 0.75);
    let b_clamped = blend_prior_anchor(&global, Some(&subgoal), 3.0);

    for i in 0..LATENT_DIM {
        assert!((b0[i] - 0.0).abs() < 1e-6);
        assert!((b50[i] - 0.4).abs() < 1e-6);
        assert!((b100[i] - 0.8).abs() < 1e-6);
        assert!((b_none[i] - 0.0).abs() < 1e-6);
        assert!((b_clamped[i] - 0.8).abs() < 1e-6);
    }

    let cfg = EnergyConfig::grounded_default();
    let e_global = evaluate_energy(&subgoal, &global, Some(&subgoal), &[], &cfg);
    let e_blended = evaluate_energy(&subgoal, &b50, Some(&subgoal), &[], &cfg);
    assert!(e_global.is_finite() && e_blended.is_finite());
    assert!(
        e_blended < e_global,
        "local subgoal prior blend must lower energy at active subgoal"
    );
}
