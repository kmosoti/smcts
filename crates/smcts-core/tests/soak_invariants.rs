use proptest::prelude::*;
use smcts_core::cdcl::{ClauseView, analyze_1uip_clause};
use smcts_core::frame::{ActionSchema, FluentSpec, FrameEncoder};
use smcts_core::machine::{CoreConfig, Directive, Mode, Observation, SmctsCore};
use smcts_core::provenance::{AtomKind, PredicateArena, ProvenanceDag, Reason};
use smcts_core::registers::{NegativeCache, PhaseKey, PositiveTrail, TrailEntry};
use smcts_core::types::{
    ActionId, CellId, Clause, CoreError, DecisionLevel, Exactness, FluentId, Lit, Stage, VarId,
};

fn exactness_strategy() -> impl Strategy<Value = Exactness> {
    prop_oneof![
        Just(Exactness::Proved),
        (1u32..512u32).prop_map(Exactness::Budget),
    ]
}

fn config_strategy() -> impl Strategy<Value = CoreConfig> {
    prop_oneof![
        Just(CoreConfig::b0()),
        Just(CoreConfig::b1()),
        Just(CoreConfig::a1()),
        Just(CoreConfig::a2()),
        Just(CoreConfig::a3()),
        Just(CoreConfig::c1()),
    ]
}

proptest! {
    #[test]
    fn exactness_meet_semilattice_laws(
        a in exactness_strategy(),
        b in exactness_strategy(),
        c in exactness_strategy(),
    ) {
        prop_assert_eq!(a.meet(a), a);
        prop_assert_eq!(a.meet(b), b.meet(a));
        prop_assert_eq!(a.meet(b).meet(c), a.meet(b.meet(c)));
        prop_assert_eq!(a.meet(Exactness::Proved), a);
    }

    #[test]
    fn i3_eager_frame_registration_and_no_lazy_invention(
        horizon in 1u16..5u16,
        n_fluents in 1u16..6u16,
        n_actions in 1u16..8u16,
        seed_bits in any::<u64>(),
    ) {
        let fluents: Vec<FluentSpec> = (0..n_fluents)
            .map(|i| FluentSpec { id: FluentId(i), persistent: true })
            .collect();
        let mut actions = Vec::new();
        for a in 0..n_actions {
            let f_pre = FluentId(((seed_bits.wrapping_add(u64::from(a))) % u64::from(n_fluents)) as u16);
            let f_add = FluentId(((seed_bits.wrapping_mul(3).wrapping_add(u64::from(a))) % u64::from(n_fluents)) as u16);
            let f_del = FluentId(((seed_bits.wrapping_mul(5).wrapping_add(u64::from(a)) + 1) % u64::from(n_fluents)) as u16);
            let del = if f_del == f_add { vec![] } else { vec![f_del] };
            actions.push(ActionSchema {
                id: ActionId(a),
                pre: vec![(f_pre, (seed_bits >> (a % 16)) & 1 == 0)],
                add: vec![f_add],
                del,
            });
        }

        let mut arena = PredicateArena::new();
        let mut prov = ProvenanceDag::new();
        let clauses = FrameEncoder::encode_segment(&mut arena, &mut prov, Stage(0), horizon, &fluents, &actions);

        // Eager registration check (I3).
        for t in 0..=horizon {
            for f in 0..n_fluents {
                prop_assert!(arena.get(AtomKind::Fluent(Stage(t), FluentId(f))).is_some());
            }
        }
        for t in 0..horizon {
            for a in 0..n_actions {
                prop_assert!(arena.get(AtomKind::Action(Stage(t), ActionId(a))).is_some());
            }
        }
        prop_assert_eq!(prov.len(), arena.len());

        // Clause count bound: Haas/Schubert avoids O(T * F * A) noop blowup.
        let eff_sum: usize = actions.iter().map(|a| a.pre.len() + a.add.len() + a.del.len()).sum();
        let mutex_max = if n_actions <= 4 { 6 } else { 3 * usize::from(n_actions) };
        let expected_upper = usize::from(horizon) * (2 * usize::from(n_fluents) + eff_sum + mutex_max);
        prop_assert!(clauses.len() <= expected_upper);

        // Unregistered variable must be rejected by analyze_1uip_clause (I3 guard).
        let unreg = VarId(arena.len() as u32 + 5);
        let trail = PositiveTrail::new();
        let bad_conflict = Clause::proved(vec![Lit::pos(unreg)], 1);
        let view = ClauseView::Slice(&clauses);
        let res = analyze_1uip_clause(&arena, &prov, &trail, &view, &bad_conflict);
        prop_assert_eq!(res, Err(CoreError::UnregisteredVar(unreg)));
    }

    #[test]
    fn i4_negative_cache_forget_schedule_and_budget_flush(
        cap in 4usize..24usize,
        init_interval in 2u64..8u64,
        budgets in prop::collection::vec(16u32..512u32, 8..32),
        new_budget in 64u32..256u32,
    ) {
        let mut cache = NegativeCache::new(cap, init_interval);
        let mut prev_interval = cache.forget_interval();
        for (i, &b) in budgets.iter().enumerate() {
            let exact = if i % 3 == 0 {
                Exactness::Proved
            } else {
                Exactness::Budget(b)
            };
            let clause = Clause::with_exactness(
                vec![Lit::pos(VarId(i as u32)), Lit::neg(VarId(i as u32 + 1))],
                3,
                exact,
                b,
            );
            cache.push(clause).expect("push cache");
            prop_assert!(cache.len() <= cap);

            let conflicts = (i as u64 + 1) * prev_interval;
            let _ = cache.evict_scheduled(conflicts);
            let now_interval = cache.forget_interval();
            prop_assert!(now_interval >= prev_interval);
            if conflicts >= prev_interval {
                prop_assert!(now_interval > prev_interval);
                prev_interval = now_interval;
            }
        }

        let _ = cache.flush_budget_below(new_budget);
        for (_, c) in cache.iter() {
            if let Exactness::Budget(b) = c.exactness {
                prop_assert!(b >= new_budget);
            }
        }
    }

    #[test]
    fn synthetic_layered_traces_preserve_i1_i2_and_terminate(
        cfg in config_strategy(),
        events in prop::collection::vec((0u8..5u8, 0u16..3u16, 0u32..4u32, any::<bool>()), 4..24),
    ) {
        let mut cfg = cfg;
        cfg.max_steps = 32;
        let mut core = SmctsCore::new(cfg);
        let a0 = core.register_atom(AtomKind::Action(Stage(0), ActionId(0)));
        let a1 = core.register_atom(AtomKind::Action(Stage(0), ActionId(1)));
        let a2 = core.register_atom(AtomKind::Action(Stage(0), ActionId(2)));
        let c0 = core.register_atom(AtomKind::Cell(CellId(0)));
        let c1 = core.register_atom(AtomKind::Cell(CellId(1)));
        let f_goal = core.register_atom(AtomKind::Fluent(Stage(1), FluentId(0)));
        core.set_goal(vec![Lit::pos(f_goal)]).expect("goal");

        let action_vars = [a0, a1, a2];
        let cell_vars = [c0, c1];
        let mut step_idx = 0usize;
        let mut dir = core.poll_directive();

        while !matches!(dir, Directive::Done(_)) {
            let ev = events[step_idx % events.len()];
            step_idx += 1;
            let obs = match dir {
                Directive::RequestRollout { stage, .. } => {
                    let aid = ActionId(ev.1 % 3);
                    let cid = CellId(ev.2 % 2);
                    let _ = stage;
                    Observation::CandidateProposed {
                        actions: vec![aid],
                        cells: vec![cid],
                        segment_fluents: vec![FluentSpec { id: FluentId(0), persistent: true }],
                        segment_actions: vec![],
                        goal_lits: vec![Lit::pos(f_goal)],
                        phase_key: PhaseKey::new(10, 20, u64::from(ev.0)),
                    }
                }
                Directive::RequestVerify { .. } => match ev.0 {
                    0 => Observation::Verified {
                        goal_reached: ev.3,
                        committed_lits: if ev.3 { vec![Lit::pos(f_goal)] } else { vec![] },
                        next_stage: core.stage(),
                    },
                    1 | 2 => {
                        let av = action_vars[(ev.1 as usize) % action_vars.len()];
                        let cv = cell_vars[(ev.2 as usize) % cell_vars.len()];
                        let mut lits = Vec::new();
                        if core.provenance().eval_lit(Lit::pos(av)) == Some(true) {
                            lits.push(Lit::neg(av));
                        }
                        if core.provenance().eval_lit(Lit::pos(cv)) == Some(true) {
                            lits.push(Lit::neg(cv));
                        }
                        if lits.is_empty() {
                            lits.push(Lit::neg(cv));
                        }
                        Observation::Refuted {
                            conflict_lits: lits,
                            cell_id: Some(CellId(ev.2 % 2)),
                            exactness: if ev.3 { Exactness::Proved } else { Exactness::Budget(64) },
                            spurious_candidate: ev.0 == 2,
                        }
                    }
                    _ => Observation::BudgetTimeout {
                        budget: 64,
                        blocking_lits: vec![],
                        cell_id: Some(CellId(ev.2 % 2)),
                    },
                },
                Directive::RequestRefine { cell_id, .. } => Observation::RefinedCells {
                    parent_cell: cell_id,
                    child_cells: vec![CellId(cell_id.0 + 10), CellId(cell_id.0 + 11)],
                    resolved: ev.3,
                    refutation_lits: None,
                    exactness: Exactness::Proved,
                },
                Directive::Done(_) => break,
            };

            dir = core.step(obs).expect("valid step");

            // I1: Non-falsification consistency holds at every non-conflict state.
            prop_assert!(core.check_i1_consistency());

            // I2: NegativeCore never admits Budget(_) or lbd > 2 clauses.
            for c in core.neg_core().clauses() {
                prop_assert_eq!(c.exactness, Exactness::Proved);
                prop_assert!(c.lbd <= 2);
            }
        }

        // Termination guaranteed within max_steps.
        prop_assert!(matches!(core.mode(), Mode::Halt(_)));
        prop_assert!(core.stats().steps <= cfg.max_steps);

        // Touch Reason/TrailEntry so imports remain grounded.
        let _ = TrailEntry {
            lit: Lit::pos(a0),
            level: DecisionLevel(0),
            implied_level: DecisionLevel(0),
            reason: Reason::Decision,
        };
    }
}
