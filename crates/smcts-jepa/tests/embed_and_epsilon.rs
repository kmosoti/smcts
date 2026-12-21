use proptest::prelude::*;
use smcts_jepa::embed::{
    CrafterFeatures, LATENT_DIM, ZendoFeatures, encode_crafter, encode_zendo, l2_distance,
};
use smcts_jepa::world_model::{EpsilonLevel, predict_step};

fn base_crafter() -> CrafterFeatures {
    CrafterFeatures {
        pos_x: 4.0,
        pos_y: 5.0,
        width: 16.0,
        height: 16.0,
        facing_dx: 1.0,
        facing_dy: 0.0,
        health: 9.0,
        max_health: 9.0,
        energy: 8.0,
        max_energy: 9.0,
        wood: 2.0,
        stone: 1.0,
        coal: 0.0,
        iron: 0.0,
        has_table: true,
        has_furnace: false,
        wood_pickaxe: false,
        stone_pickaxe: false,
        iron_pickaxe: false,
        sword_tier: 0,
        nearest_tree_dx: 2.0,
        nearest_tree_dy: -1.0,
        nearest_tree_dist: 3.0,
        nearest_stone_dx: -3.0,
        nearest_stone_dy: 2.0,
        nearest_stone_dist: 5.0,
        nearest_iron_dx: 6.0,
        nearest_iron_dy: 4.0,
        nearest_iron_dist: 10.0,
        nearest_hazard_dx: -4.0,
        nearest_hazard_dy: -4.0,
        nearest_hazard_dist: 8.0,
        local_passable_ratio: 0.75,
        local_resource_density: 0.25,
        step_progress: 0.2,
        goal_tier_progress: 0.3,
    }
}

fn base_zendo() -> ZendoFeatures {
    ZendoFeatures {
        piece_count: 3.0,
        color_dist: [0.5, 0.25, 0.25],
        size_dist: [0.33, 0.34, 0.33],
        shape_dist: [0.5, 0.5, 0.0],
        orientation_dist: [0.6, 0.2, 0.2],
        grounded_ratio: 0.67,
        relational_cooccurrence: 0.5,
        same_color_pair_ratio: 0.33,
        size_monotonicity: 0.75,
        parity_ratio: 0.5,
        rule_hypothesis_scores: [0.4, 0.3, 0.2, 0.1],
        hypothesis_entropy: 0.8,
        counterexample_margin: 0.6,
        step_progress: 0.25,
    }
}

#[test]
fn latent_dim_is_at_least_16_and_equals_24() {
    const { assert!(LATENT_DIM >= 16) };
    assert_eq!(LATENT_DIM, 24);
}

#[test]
fn crafter_encoding_is_continuously_sensitive_across_features() {
    let f0 = base_crafter();
    let z0 = encode_crafter(&f0);

    let mut f_pos = f0.clone();
    f_pos.pos_x += 0.37;
    assert!(l2_distance(&z0, &encode_crafter(&f_pos)) > 0.01);

    let mut f_grad = f0.clone();
    f_grad.nearest_tree_dist += 0.5;
    assert!(l2_distance(&z0, &encode_crafter(&f_grad)) > 0.005);

    let mut f_occ = f0.clone();
    f_occ.local_passable_ratio = 0.42;
    assert!(l2_distance(&z0, &encode_crafter(&f_occ)) > 0.1);

    let mut f_tech = f0.clone();
    f_tech.stone_pickaxe = true;
    assert!(l2_distance(&z0, &encode_crafter(&f_tech)) > 0.05);

    let mut f_theta = f0;
    f_theta.step_progress = 0.85;
    assert!(l2_distance(&z0, &encode_crafter(&f_theta)) > 0.1);
}

#[test]
fn zendo_encoding_is_continuously_sensitive_across_features() {
    let f0 = base_zendo();
    let z0 = encode_zendo(&f0);

    let mut f_color = f0.clone();
    f_color.color_dist = [0.2, 0.5, 0.3];
    assert!(l2_distance(&z0, &encode_zendo(&f_color)) > 0.1);

    let mut f_rel = f0.clone();
    f_rel.relational_cooccurrence = 0.9;
    assert!(l2_distance(&z0, &encode_zendo(&f_rel)) > 0.1);

    let mut f_parity = f0.clone();
    f_parity.parity_ratio = 0.15;
    assert!(l2_distance(&z0, &encode_zendo(&f_parity)) > 0.1);

    let mut f_rule = f0;
    f_rule.rule_hypothesis_scores = [0.1, 0.7, 0.1, 0.1];
    assert!(l2_distance(&z0, &encode_zendo(&f_rule)) > 0.1);
}

#[test]
fn epsilon_levels_have_exact_basis_points() {
    assert_eq!(EpsilonLevel::Zero.basis_points(), 0);
    assert_eq!(EpsilonLevel::E001.basis_points(), 100);
    assert_eq!(EpsilonLevel::E003.basis_points(), 300);
    assert_eq!(EpsilonLevel::E010.basis_points(), 1000);
    assert!((EpsilonLevel::Zero.as_f64() - 0.0).abs() < 1e-12);
    assert!((EpsilonLevel::E001.as_f64() - 0.01).abs() < 1e-12);
    assert!((EpsilonLevel::E003.as_f64() - 0.03).abs() < 1e-12);
    assert!((EpsilonLevel::E010.as_f64() - 0.10).abs() < 1e-12);
}

#[test]
fn zero_epsilon_never_triggers_false_affordance_and_is_deterministic() {
    let z = encode_crafter(&base_crafter());
    for action in 0..17 {
        for seed in 0..64 {
            let p1 = predict_step(&z, action, EpsilonLevel::Zero, seed);
            let p2 = predict_step(&z, action, EpsilonLevel::Zero, seed);
            assert_eq!(p1, p2);
            assert!(!p1.false_affordance_triggered);
        }
    }
}

#[test]
fn nonzero_epsilon_injects_deterministic_biased_false_affordance_traps() {
    // Low tech-tree (z[9] < 0.25) and close hazard (z[19] > 0.75) -> gated crafting action.
    let mut f = base_crafter();
    f.has_table = false;
    f.nearest_hazard_dist = 0.1;
    let z = encode_crafter(&f);
    let gated_action = 12; // crafting action with prerequisite & hazard risk

    let nominal = predict_step(&z, gated_action, EpsilonLevel::Zero, 42);
    assert!(!nominal.false_affordance_triggered);

    let mut triggered = 0usize;
    let mut biased_traps = 0usize;
    let total = 4000usize;
    for seed in 0..total as u64 {
        let pred = predict_step(&z, gated_action, EpsilonLevel::E010, seed);
        assert_eq!(
            pred,
            predict_step(&z, gated_action, EpsilonLevel::E010, seed)
        );
        if pred.false_affordance_triggered {
            triggered += 1;
            // Biased false affordance: higher optimistic reward, bypassed tech jump,
            // and underestimated hazard proximity compared to nominal prediction.
            if pred.reward > nominal.reward + 0.1
                && pred.z_next[9] > nominal.z_next[9] + 0.05
                && pred.z_next[19] < nominal.z_next[19] - 0.1
            {
                biased_traps += 1;
            }
        }
    }
    let rate = triggered as f64 / total as f64;
    assert!(
        (0.08..=0.12).contains(&rate),
        "expected ~10% trap rate for E010, got {rate}"
    );
    assert_eq!(biased_traps, triggered);
}

proptest! {
    #[test]
    fn prop_crafter_encoding_bounded_in_unit_hypercube(
        px in -100.0f32..100.0,
        py in -100.0f32..100.0,
        health in -5.0f32..25.0,
        wood in -2.0f32..50.0,
        stone in -2.0f32..50.0,
        tree_dist in -5.0f32..50.0,
        hazard_dist in -5.0f32..50.0,
        passable in -1.0f32..2.0,
        progress in -1.0f32..2.0,
        has_table in any::<bool>(),
        stone_pickaxe in any::<bool>(),
    ) {
        let mut f = base_crafter();
        f.pos_x = px;
        f.pos_y = py;
        f.health = health;
        f.wood = wood;
        f.stone = stone;
        f.nearest_tree_dist = tree_dist;
        f.nearest_hazard_dist = hazard_dist;
        f.local_passable_ratio = passable;
        f.step_progress = progress;
        f.has_table = has_table;
        f.stone_pickaxe = stone_pickaxe;

        let z = encode_crafter(&f);
        for val in z {
            prop_assert!(val.is_finite());
            prop_assert!((0.0..=1.0).contains(&val));
        }
    }

    #[test]
    fn prop_zendo_encoding_bounded_in_unit_hypercube(
        pieces in 0.0f32..10.0,
        c0 in 0.0f32..1.0,
        c1 in 0.0f32..1.0,
        rel in 0.0f32..1.0,
        mono in 0.0f32..1.0,
        parity in 0.0f32..1.0,
        r0 in 0.0f32..1.0,
        margin in 0.0f32..1.0,
        progress in 0.0f32..1.0,
    ) {
        let mut f = base_zendo();
        f.piece_count = pieces;
        f.color_dist = [c0, c1, (1.0 - c0 - c1).max(0.0)];
        f.relational_cooccurrence = rel;
        f.size_monotonicity = mono;
        f.parity_ratio = parity;
        f.rule_hypothesis_scores = [r0, 1.0 - r0, 0.2, 0.1];
        f.counterexample_margin = margin;
        f.step_progress = progress;

        let z = encode_zendo(&f);
        for val in z {
            prop_assert!(val.is_finite());
            prop_assert!((0.0..=1.0).contains(&val));
        }
    }
}
