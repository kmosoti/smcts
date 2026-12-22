use proptest::prelude::*;
use smcts_bridge::BridgeError;
use smcts_bridge::cegar::{CegarOutcome, classify_and_refine};
use smcts_bridge::cell::{CELL_DIM, CellRegistry, D_MAX, HyperCell};
use smcts_core::provenance::{AtomKind, PredicateArena};
use smcts_core::types::{CellId, Exactness};

fn point_with(val: f32) -> [f32; CELL_DIM] {
    [val; CELL_DIM]
}

#[test]
fn unit_hypercube_geometry_and_bisection_depth_limit() {
    let mut cell = HyperCell::unit_hypercube(CellId(0));
    assert_eq!(CELL_DIM, 24);
    assert_eq!(D_MAX, 4);
    assert!(cell.contains(&point_with(0.0)));
    assert!(cell.contains(&point_with(0.5)));
    assert!(cell.contains(&point_with(1.0)));
    assert!(!cell.contains(&point_with(1.01)));
    assert!((cell.dist_to_point(&point_with(0.5)) - 0.0).abs() < 1e-6);

    let mut outside = point_with(0.5);
    outside[3] = 1.5;
    assert!((cell.dist_to_point(&outside) - 0.5).abs() < 1e-6);

    let mut next_id = 1u32;
    for d in 0..D_MAX {
        let dim = (d as usize) * 3;
        let expected_mid = cell.midpoint(dim);
        let (left, right) = cell
            .bisect(dim, CellId(next_id), CellId(next_id + 1))
            .expect("depth < D_MAX must bisect");
        next_id += 2;
        assert_eq!(left.depth, d + 1);
        assert_eq!(right.depth, d + 1);
        assert_eq!(left.split_dim, Some(dim as u8));
        assert_eq!(right.split_dim, Some(dim as u8));
        assert!((left.hi[dim] - expected_mid).abs() < 1e-6);
        assert!((right.lo[dim] - expected_mid).abs() < 1e-6);
        cell = right;
    }

    assert_eq!(cell.depth, D_MAX);
    let err = cell
        .bisect(0, CellId(next_id), CellId(next_id + 1))
        .expect_err("depth == D_MAX must fail");
    assert_eq!(
        err,
        BridgeError::MaxDepthReached {
            depth: D_MAX,
            max_depth: D_MAX,
        }
    );
}

#[test]
fn cegar_refutes_all_infeasible_and_rejects_empty_or_feasible_only() {
    let cell = HyperCell::unit_hypercube(CellId(10));
    let neg_a = point_with(0.2);
    let neg_b = point_with(0.8);

    let outcome = classify_and_refine(
        &cell,
        &[(neg_a, false), (neg_b, false)],
        CellId(11),
        CellId(12),
    )
    .expect("infeasible witnesses should refute");
    assert_eq!(
        outcome,
        CegarOutcome::ConcreteRefutation {
            cell_id: CellId(10),
            exactness: Exactness::Proved,
        }
    );

    let empty_outcome = classify_and_refine(&cell, &[], CellId(11), CellId(12));
    assert_eq!(empty_outcome, Err(BridgeError::NoInfeasibleWitness));

    let only_feasible = classify_and_refine(&cell, &[(neg_a, true)], CellId(11), CellId(12));
    assert_eq!(only_feasible, Err(BridgeError::NoInfeasibleWitness));
}

#[test]
fn cegar_degenerate_zero_width_cell_refutes_without_splitting() {
    let zero_cell = HyperCell {
        id: CellId(30),
        lo: [0.5; CELL_DIM],
        hi: [0.5; CELL_DIM],
        depth: 0,
        split_dim: None,
    };
    let pos = point_with(0.5);
    let mut neg = point_with(0.5);
    neg[0] = 0.5;

    let mixed_outcome = classify_and_refine(
        &zero_cell,
        &[(pos, true), (neg, false)],
        CellId(31),
        CellId(32),
    )
    .expect("degenerate mixed cell should return Budget(0) refutation");
    assert_eq!(
        mixed_outcome,
        CegarOutcome::ConcreteRefutation {
            cell_id: CellId(30),
            exactness: Exactness::Budget(0),
        }
    );

    let neg_only = classify_and_refine(&zero_cell, &[(neg, false)], CellId(31), CellId(32))
        .expect("degenerate infeasible-only cell should refute as Proved");
    assert_eq!(
        neg_only,
        CegarOutcome::ConcreteRefutation {
            cell_id: CellId(30),
            exactness: Exactness::Proved,
        }
    );

    // Partially degenerate: only axis 23 has non-zero width, even though axis 0 separates means.
    let mut partial_cell = zero_cell;
    partial_cell.id = CellId(33);
    partial_cell.lo[23] = 0.0;
    partial_cell.hi[23] = 1.0;
    let mut p_partial = point_with(0.5);
    p_partial[0] = 0.9;
    p_partial[23] = 0.8;
    let mut n_partial = point_with(0.5);
    n_partial[0] = 0.1;
    n_partial[23] = 0.2;
    let partial_outcome = classify_and_refine(
        &partial_cell,
        &[(p_partial, true), (n_partial, false)],
        CellId(34),
        CellId(35),
    )
    .expect("partially degenerate cell splits only along non-degenerate axis");
    match partial_outcome {
        CegarOutcome::SpuriousSplit { split_dim, .. } => assert_eq!(split_dim, 23),
        CegarOutcome::ConcreteRefutation { .. } => panic!("expected SpuriousSplit on axis 23"),
    }
}

#[test]
fn cegar_selects_max_normalized_separation_and_tie_breakers() {
    let cell = HyperCell::unit_hypercube(CellId(0));

    // Dimension 5 separates feasible (0.9) from infeasible (0.1), all others identical.
    let mut pos = point_with(0.5);
    pos[5] = 0.9;
    let mut neg = point_with(0.5);
    neg[5] = 0.1;
    let outcome = classify_and_refine(&cell, &[(pos, true), (neg, false)], CellId(1), CellId(2))
        .expect("mixed witnesses at depth 0 must split");
    match outcome {
        CegarOutcome::SpuriousSplit {
            parent,
            left,
            right,
            split_dim,
        } => {
            assert_eq!(parent, CellId(0));
            assert_eq!(split_dim, 5);
            assert!(left.contains(&neg));
            assert!(!left.contains(&pos));
            assert!(right.contains(&pos));
            assert!(!right.contains(&neg));
        }
        CegarOutcome::ConcreteRefutation { .. } => panic!("expected SpuriousSplit"),
    }

    // Exact separation tie between dim 2 and dim 7 -> lowest index (2) wins.
    let mut pos_tie = point_with(0.5);
    pos_tie[2] = 0.8;
    pos_tie[7] = 0.8;
    let mut neg_tie = point_with(0.5);
    neg_tie[2] = 0.2;
    neg_tie[7] = 0.2;
    let tie_outcome = classify_and_refine(
        &cell,
        &[(pos_tie, true), (neg_tie, false)],
        CellId(3),
        CellId(4),
    )
    .expect("tied split");
    match tie_outcome {
        CegarOutcome::SpuriousSplit { split_dim, .. } => assert_eq!(split_dim, 2),
        CegarOutcome::ConcreteRefutation { .. } => panic!("expected SpuriousSplit"),
    }

    // Coincident means (both feasible and infeasible symmetric around 0.5) -> widest axis wins.
    let mut wide_cell = HyperCell::unit_hypercube(CellId(20));
    wide_cell.hi[11] = 4.0;
    let mut p1 = point_with(0.5);
    p1[1] = 0.2;
    let mut p2 = point_with(0.5);
    p2[1] = 0.8;
    let mut n1 = point_with(0.5);
    n1[1] = 0.3;
    let mut n2 = point_with(0.5);
    n2[1] = 0.7;
    let fallback = classify_and_refine(
        &wide_cell,
        &[(p1, true), (p2, true), (n1, false), (n2, false)],
        CellId(21),
        CellId(22),
    )
    .expect("coincident means should fall back to widest axis");
    match fallback {
        CegarOutcome::SpuriousSplit { split_dim, .. } => assert_eq!(split_dim, 11),
        CegarOutcome::ConcreteRefutation { .. } => panic!("expected SpuriousSplit"),
    }
}

#[test]
fn cegar_depth_ceiling_downgrades_mixed_cell_to_budget_zero() {
    let mut cell = HyperCell::unit_hypercube(CellId(0));
    let mut next = 1u32;
    let mut pos = point_with(0.5);
    pos[0] = 0.99;
    let mut neg = point_with(0.5);
    neg[0] = 0.98;

    for expected_depth in 1..=D_MAX {
        let out = classify_and_refine(
            &cell,
            &[(pos, true), (neg, false)],
            CellId(next),
            CellId(next + 1),
        )
        .expect("split before D_MAX");
        next += 2;
        match out {
            CegarOutcome::SpuriousSplit { right, .. } => {
                assert_eq!(right.depth, expected_depth);
                cell = right;
            }
            CegarOutcome::ConcreteRefutation { .. } => panic!("expected split before D_MAX"),
        }
    }

    let at_ceiling = classify_and_refine(
        &cell,
        &[(pos, true), (neg, false)],
        CellId(next),
        CellId(next + 1),
    )
    .expect("mixed at D_MAX must return Budget(0)");
    assert_eq!(
        at_ceiling,
        CegarOutcome::ConcreteRefutation {
            cell_id: cell.id,
            exactness: Exactness::Budget(0),
        }
    );
}

#[test]
fn cell_registry_eagerly_registers_cells_in_predicate_arena() {
    let mut arena = PredicateArena::new();
    let mut reg = CellRegistry::new();
    let (root, root_var) = reg.register_unit_hypercube(&mut arena);
    assert_eq!(arena.kind(root_var), Some(AtomKind::Cell(root.id)));
    assert_eq!(reg.allocated_count(), 1);
    assert_eq!(reg.active_count(), 1);

    let (left, right, left_var, right_var) = reg
        .split_and_register(root.id, 4, &mut arena)
        .expect("split root");
    assert!(!reg.is_active(root.id));
    assert!(reg.is_active(left.id));
    assert!(reg.is_active(right.id));
    assert_eq!(reg.allocated_count(), 3);
    assert_eq!(reg.active_count(), 2);
    assert_eq!(arena.kind(left_var), Some(AtomKind::Cell(left.id)));
    assert_eq!(arena.kind(right_var), Some(AtomKind::Cell(right.id)));
}

proptest! {
    #[test]
    fn bisect_partitions_points_and_never_proves_mixed_cells(
        dim in 0usize..CELL_DIM,
        depth in 0u8..D_MAX,
        frac in 0.0f32..=1.0f32,
        sep in 0.05f32..0.45f32,
    ) {
        let mut cell = HyperCell::unit_hypercube(CellId(1));
        cell.depth = depth;
        let (left, right) = cell.bisect(dim, CellId(2), CellId(3)).expect("bisect");
        assert_eq!(left.depth, depth + 1);
        assert_eq!(right.depth, depth + 1);

        let mut pt = point_with(0.5);
        pt[dim] = frac;
        prop_assert!(left.contains(&pt) || right.contains(&pt));

        let mut pos = point_with(0.5);
        pos[dim] = 0.5 + sep;
        let mut neg = point_with(0.5);
        neg[dim] = 0.5 - sep;
        let outcome = classify_and_refine(&cell, &[(pos, true), (neg, false)], CellId(2), CellId(3))
            .expect("mixed classification");
        match outcome {
            CegarOutcome::SpuriousSplit { .. } => {}
            CegarOutcome::ConcreteRefutation { exactness, .. } => {
                prop_assert_ne!(exactness, Exactness::Proved);
            }
        }
    }
}
