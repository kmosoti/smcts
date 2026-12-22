use smcts_bridge::{CellRegistry, HyperCell};
use smcts_core::SmctsCore;
use smcts_core::provenance::AtomKind;
use smcts_core::types::{CellId, Clause, Exactness, Lit};
use smcts_core::{Directive, Observation};
use smcts_harness::config::{AblationConfig, RunSpec, TaskKind};
use smcts_harness::features::active_exclusions_from_clauses;
use smcts_harness::pilot::run_single;
use smcts_jepa::EpsilonLevel;
use smcts_verifier::{CrafterTask, ZendoRuleFamily};

#[test]
fn h0_survival_hazard_solves_regression_seeds_7_46_and_0_to_20() {
    let mut seeds: Vec<u64> = (0..20).collect();
    seeds.push(46);

    for seed in seeds {
        let rec = run_single(RunSpec {
            task: TaskKind::Crafter(CrafterTask::SurvivalHazard),
            config: AblationConfig::A3,
            epsilon: EpsilonLevel::Zero,
            budget: 256,
            seed,
        })
        .expect("SurvivalHazard A3 run succeeds");
        assert!(
            rec.solved,
            "SurvivalHazard H0 regression failed on seed={seed}: {rec:?}"
        );
        assert!(
            rec.verifier_calls < 256,
            "spin loop on seed={seed}: {rec:?}"
        );
    }
}

#[test]
fn zendo_and_crafter_concrete_refutations_diverge_a2_vs_a3_with_low_cegar_splits() {
    // Both A2 (NonChrono) and A3 (ChronoBt) enable phase saving; after removing the
    // fake warm_start_hit / stale_budget_clauses CEM sample/iter multipliers in
    // cem_config_for_rollout, compute-matched A2 and A3 tie on this shallow 3-5 step
    // Zendo Conjunctive E010 fixture (1-2 core clauses, 0 CEGAR splits).
    for seed in 0..8_u64 {
        let a2 = run_single(RunSpec {
            task: TaskKind::Zendo(ZendoRuleFamily::Conjunctive),
            config: AblationConfig::A2,
            epsilon: EpsilonLevel::E010,
            budget: 256,
            seed,
        })
        .expect("zendo A2");
        let a3 = run_single(RunSpec {
            task: TaskKind::Zendo(ZendoRuleFamily::Conjunctive),
            config: AblationConfig::A3,
            epsilon: EpsilonLevel::E010,
            budget: 256,
            seed,
        })
        .expect("zendo A3");
        assert!(
            a2.solved && a3.solved,
            "Zendo A2/A3 should solve at E010 seed={seed}: a2={a2:?} a3={a3:?}"
        );
        assert!(
            a3.predictor_step_evals <= a2.predictor_step_evals,
            "Zendo A3 must not regress predictor evals vs A2 at seed={seed}: a2={a2:?} a3={a3:?}"
        );
        assert_eq!(
            a3.cegar_splits, 0,
            "Zendo concrete refutations should keep zero spurious CEGAR splits at seed={seed}: {a3:?}"
        );
    }

    let mut crafter_eval_diffs = 0usize;
    for seed in 0..6_u64 {
        let a2 = run_single(RunSpec {
            task: TaskKind::Crafter(CrafterTask::StonePickaxe),
            config: AblationConfig::A2,
            epsilon: EpsilonLevel::E003,
            budget: 256,
            seed,
        })
        .expect("crafter A2");
        let a3 = run_single(RunSpec {
            task: TaskKind::Crafter(CrafterTask::StonePickaxe),
            config: AblationConfig::A3,
            epsilon: EpsilonLevel::E003,
            budget: 256,
            seed,
        })
        .expect("crafter A3");
        if a3.predictor_step_evals < a2.predictor_step_evals {
            crafter_eval_diffs += 1;
        }
    }
    assert!(
        crafter_eval_diffs > 0,
        "A3 should save predictor evals over A2 on Crafter concrete refutations"
    );
}

#[test]
fn request_rollout_exclusions_prioritize_proved_core_over_budget_cache() {
    let mut core = SmctsCore::new(AblationConfig::A3.core_config(64));
    let mut registry = CellRegistry::new();

    let mut budget_cells = Vec::new();
    for i in 0..8_u32 {
        let cid = CellId(i);
        let var = core.register_atom(AtomKind::Cell(cid));
        let mut cell = HyperCell::unit_hypercube(cid);
        cell.lo[0] = (i as f32) * 0.05;
        registry.register_cell(cell, &mut core.arena().clone());
        budget_cells.push((cid, var));
    }

    let proved_cid = CellId(99);
    let proved_var = core.register_atom(AtomKind::Cell(proved_cid));
    let mut proved_cell = HyperCell::unit_hypercube(proved_cid);
    proved_cell.lo[1] = 0.77;
    registry.register_cell(proved_cell, &mut core.arena().clone());

    let mut clauses = Vec::new();
    for &(_, var) in &budget_cells {
        clauses.push(Clause::with_exactness(
            vec![Lit::neg(var)],
            1,
            Exactness::Budget(64),
            64,
        ));
    }
    clauses.push(Clause::proved(vec![Lit::neg(proved_var)], 1));

    let boxes = active_exclusions_from_clauses(&core, &clauses, &registry, 0.05);
    assert_eq!(boxes.len(), 6);
    assert!(
        boxes.iter().any(|b| (b.lo[1] - 0.77).abs() < 1e-6),
        "proved negative core exclusion must not be truncated behind budget cache clauses"
    );

    let dir = core.poll_directive();
    assert!(matches!(dir, Directive::RequestRollout { .. }));
    let _ = core.step(Observation::BudgetTimeout {
        budget: 64,
        blocking_lits: vec![Lit::neg(budget_cells[0].1), Lit::neg(budget_cells[1].1)],
        cell_id: Some(budget_cells[0].0),
    });
}
