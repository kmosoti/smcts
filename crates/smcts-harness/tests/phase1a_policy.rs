use smcts_bridge::{CegarPolicy, CellRegistry, HyperCell};
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{Lit, Stage};
use smcts_core::{Observation, SmctsCore};
use smcts_harness::config::AblationConfig;
use smcts_harness::core_loop::handle_refutation_at_step;
use smcts_harness::report::{HypothesisStatus, generate_report};
use smcts_harness::telemetry::PilotRecord;
use smcts_harness::zendo_policy::{
    ZENDO_EXP_KOAN_ACTION_BASE, ZENDO_RULE_ACTION_BASE, ZendoMove, select_zendo_step,
};
use smcts_jepa::{ZENDO_EXP_COUNT, ZENDO_MOVE_COUNT};
use smcts_verifier::{ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily};

fn mk_rec(cfg: &str, task: &str, budget: u32, seed: u64, solved: bool) -> PilotRecord {
    PilotRecord {
        env: "crafter".to_string(),
        task: task.to_string(),
        config: cfg.to_string(),
        epsilon: 0.0,
        budget,
        seed,
        solved,
        steps: 10,
        predictor_step_evals: 100,
        verifier_calls: 2,
        symbolic_cpu_ns: 1000,
        ood_events: 0,
        cegar_splits: 0,
        core_clauses: 0,
        cache_evictions: 0,
    }
}

#[test]
fn spurious_split_bans_only_infeasible_child_and_never_positive_witness() {
    let mut core = SmctsCore::new(AblationConfig::A3.core_config(64));
    let mut reg = CellRegistry::new();
    let root = HyperCell::unit_hypercube(reg.allocate_id());
    reg.register_cell(root, &mut core.arena().clone());
    let _ = core.register_atom(AtomKind::Cell(root.id));
    let _ = core.step(Observation::CandidateProposed {
        actions: vec![],
        cells: vec![root.id],
        segment_fluents: vec![],
        segment_actions: vec![],
        goal_lits: vec![],
        phase_key: PhaseKey::new(1, 0, 0),
    });

    // Negative witness sits in LEFT (x0 = 0.1), positive witness sits in RIGHT (x0 = 0.9).
    let (mut z_neg, mut z_pos) = ([0.5f32; 24], [0.5f32; 24]);
    z_neg[0] = 0.1;
    z_pos[0] = 0.9;
    let mut sym_ns = 0u64;
    let _ = handle_refutation_at_step(
        &mut core,
        &mut reg,
        AblationConfig::A3,
        &root,
        Stage(0),
        &[],
        None,
        &z_pos,
        &z_neg,
        true,
        CegarPolicy::eager(),
        &[(z_pos, true), (z_neg, false)],
        64,
        &mut sym_ns,
    )
    .expect("spurious split");

    let left_cell = reg
        .active_cells()
        .into_iter()
        .find(|c| c.contains(&z_neg))
        .expect("left");
    let right_cell = reg
        .active_cells()
        .into_iter()
        .find(|c| c.contains(&z_pos))
        .expect("right");
    let l_var = core
        .arena()
        .get(AtomKind::Cell(left_cell.id))
        .expect("l var");
    let r_var = core
        .arena()
        .get(AtomKind::Cell(right_cell.id))
        .expect("r var");
    assert_ne!(
        core.provenance().eval_lit(Lit::pos(r_var)),
        Some(false),
        "right child with positive witness must never be banned"
    );
    assert!(
        core.neg_core()
            .clauses()
            .iter()
            .any(|c| c.lits == vec![Lit::neg(l_var)]),
        "left child holding only negative witness should be refuted"
    );
    assert!(
        !core
            .neg_core()
            .clauses()
            .iter()
            .any(|c| c.lits == vec![Lit::neg(r_var)]),
        "right child holding positive witness must not appear as unit ban in neg_core"
    );
}

#[test]
fn zendo_policy_maps_all_91_moves_uniformly_without_modulo_bias() {
    let all_rules = ZendoRule::all_rules();
    assert_eq!(all_rules.len(), 66);
    assert_eq!(ZENDO_MOVE_COUNT, 91);
    let mut counts = vec![0usize; all_rules.len()];
    let mut koan_exps = 0usize;
    for mv_id in 0..ZENDO_MOVE_COUNT {
        let mut env = ZendoEnv::new(ZendoConfig {
            seed: 1,
            family: ZendoRuleFamily::SingleFeature,
            max_steps: 16,
            hide_counterexamples: false,
        });
        let mut vc = 0usize;
        let (aids, ok, _, _) = select_zendo_step(
            &mut env,
            &all_rules,
            &all_rules,
            &[mv_id],
            false,
            false,
            &mut vc,
        );
        assert_eq!(vc, 1, "every non-blocked move must call the verifier once");
        if aids[0].0 >= ZENDO_RULE_ACTION_BASE {
            let ri = (aids[0].0 - ZENDO_RULE_ACTION_BASE) as usize;
            assert_eq!(
                ZendoMove::from_move_id(mv_id),
                ZendoMove::SubmitRule(ri as u8)
            );
            counts[ri] += 1;
        } else {
            assert!(
                (ZENDO_EXP_KOAN_ACTION_BASE..ZENDO_EXP_KOAN_ACTION_BASE + ZENDO_EXP_COUNT as u16)
                    .contains(&aids[0].0),
                "unexpected koan ActionId {:?}",
                aids[0]
            );
            assert!(ok, "synthesized koan must be accepted by ZendoEnv");
            koan_exps += 1;
        }
    }
    assert_eq!(koan_exps, ZENDO_EXP_COUNT);
    assert!(
        counts.iter().all(|&c| c == 1),
        "expected exact 1 slot per rule, got {counts:?}"
    );
}

#[test]
fn report_gates_n1_supported_on_holm_adjusted_p_value() {
    let mut recs = Vec::new();
    // 100% win across 4 seeds => raw bootstrap p = 1/(500+1) ~ 0.002, p_holm < 0.05 => Supported.
    for seed in 0..4u64 {
        recs.push(mk_rec("A3", "StonePickaxe", 256, seed, true));
        recs.push(mk_rec("RANDOM", "StonePickaxe", 256, seed, false));
    }
    let rep_ok = generate_report(&recs, 500, 77);
    let n1_ok = rep_ok
        .evaluations
        .iter()
        .find(|e| e.hypothesis == "N1" && e.comparison == "A3 vs RANDOM")
        .expect("N1 eval");
    assert!(n1_ok.p_holm < 0.05 || n1_ok.status != HypothesisStatus::Supported);

    // 2/4 vs 0/4 with small n_boot => verify invariant holds strictly across all N1 entries.
    let mut recs_weak = Vec::new();
    for seed in 0..4u64 {
        recs_weak.push(mk_rec("A3", "StonePickaxe", 256, seed, seed < 3));
        recs_weak.push(mk_rec("RANDOM", "StonePickaxe", 256, seed, false));
    }
    let rep_w = generate_report(&recs_weak, 500, 77);
    for ev in rep_w.evaluations.iter().filter(|e| e.hypothesis == "N1") {
        if ev.p_holm >= 0.05 {
            assert_ne!(ev.status, HypothesisStatus::Supported);
        }
    }
}
