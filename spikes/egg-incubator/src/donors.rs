//! What each donor crate adds over a few lines of plain Rust in this world.

use crate::life::shrink;
use crate::world::{BASE, Clause, MOVES, REGS, STATES, World, digit, step};
use proptest::strategy::{Strategy, ValueTree};
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
use rand::Rng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use std::time::Instant;
use varisat::{ExtendFormula, Lit, Solver};

fn var(r: usize, v: usize) -> isize {
    (r * BASE + v + 1) as isize
}

fn mv_var(m: usize) -> isize {
    (REGS * BASE + m + 1) as isize
}

/// Ask "is this move banned?" of a CDCL solver and of a direct clause scan.
/// Returns `(disagreements, solver ns/query, scan ns/query)`.
pub fn nogood_lookup(clauses: &[Clause], queries: usize, rng: &mut ChaCha8Rng) -> (usize, u128, u128) {
    let mut solver = Solver::new();
    for c in clauses {
        let mut lits: Vec<Lit> = c.when.iter().map(|&(r, v)| Lit::from_dimacs(-var(r, v))).collect();
        lits.push(Lit::from_dimacs(-mv_var(c.mv)));
        solver.add_clause(&lits);
    }
    let asks: Vec<(usize, usize)> =
        (0..queries).map(|_| (rng.random_range(0..STATES), rng.random_range(0..MOVES))).collect();
    let t = Instant::now();
    let by_solver: Vec<bool> = asks
        .iter()
        .map(|&(s, m)| {
            let mut a: Vec<Lit> = (0..REGS).map(|r| Lit::from_dimacs(var(r, digit(s, r)))).collect();
            a.push(Lit::from_dimacs(mv_var(m)));
            solver.assume(&a);
            !solver.solve().expect("solver runs")
        })
        .collect();
    let solver_ns = t.elapsed().as_nanos() / queries as u128;
    let t = Instant::now();
    let by_scan: Vec<bool> = asks.iter().map(|&(s, m)| clauses.iter().any(|c| c.covers(s, m))).collect();
    let scan_ns = t.elapsed().as_nanos() / queries as u128;
    let wrong = by_solver.iter().zip(&by_scan).filter(|(a, b)| a != b).count();
    (wrong, solver_ns, scan_ns)
}

/// Replay a move list; `Some` holds the fatal `(state, move)`.
fn dies(w: &World, trace: &[usize]) -> Option<(usize, usize)> {
    let mut s = w.start;
    for &m in trace {
        if w.kills(s, m) {
            return Some((s, m));
        }
        s = step(s, m);
    }
    None
}

#[derive(Default, Debug)]
pub struct ShrinkRow {
    pub recorded: usize,
    pub proptest_len: usize,
    pub proptest_replays: usize,
    pub ddmin_len: usize,
    pub ddmin_replays: usize,
    /// Conditions left after interventions on the fatal state (a true hazard has two).
    pub conditions: usize,
    pub interventions: usize,
}

/// Shrink one recorded death three ways.
pub fn shrink_death(w: &World, rng: &mut ChaCha8Rng) -> Option<ShrinkRow> {
    let mut trace: Vec<usize> = (0..500).map(|_| rng.random_range(0..MOVES)).collect();
    let mut s = w.start;
    let end = trace.iter().position(|&m| {
        let dead = w.kills(s, m);
        s = step(s, m);
        dead
    })?;
    trace.truncate(end + 1);
    if trace.len() < 8 {
        return None;
    }
    let mut row = ShrinkRow { recorded: trace.len(), ..ShrinkRow::default() };

    // proptest cannot shrink a value it did not generate, so wrap the recording in a strategy
    // over its subsequences and draw until one still dies.
    let strategy = proptest::sample::subsequence(trace.clone(), 0..=trace.len());
    let mut seed = [0u8; 32];
    rng.fill(&mut seed);
    let mut runner = TestRunner::new_with_rng(Config::default(), TestRng::from_seed(RngAlgorithm::ChaCha, &seed));
    let mut tree = loop {
        let tree = strategy.new_tree(&mut runner).ok()?;
        row.proptest_replays += 1;
        if dies(w, &tree.current()).is_some() {
            break tree;
        }
    };
    let mut best = tree.current();
    let mut more = tree.simplify();
    while more {
        row.proptest_replays += 1;
        more = if dies(w, &tree.current()).is_some() {
            best = tree.current();
            tree.simplify()
        } else {
            tree.complicate()
        };
    }
    row.proptest_len = best.len();

    // Greedy one-at-a-time deletion to a fixpoint.
    let mut i = 0;
    while i < trace.len() {
        let mut shorter = trace.clone();
        shorter.remove(i);
        row.ddmin_replays += 1;
        if dies(w, &shorter).is_some() {
            trace = shorter;
            i = 0;
        } else {
            i += 1;
        }
    }
    row.ddmin_len = trace.len();
    let (at, mv) = dies(w, &trace)?;
    row.conditions = shrink(w, at, mv, BASE - 1, &mut row.interventions, rng).when.len();
    Some(row)
}

/// Equality saturation of one `n`-move macro under associativity and commutativity.
/// Returns `(tuples, milliseconds)` at saturation.
pub fn saturate_moves(n: usize) -> (usize, u128) {
    let mut e = egglog::EGraph::default();
    let term = (1..n).fold("(Mv 0)".to_string(), |t, i| format!("(Seq {t} (Mv {i}))"));
    let program = format!(
        "(datatype M (Mv i64) (Seq M M))
         (rewrite (Seq a b) (Seq b a))
         (rewrite (Seq (Seq a b) c) (Seq a (Seq b c)))
         (rewrite (Seq a (Seq b c)) (Seq (Seq a b) c))
         {term}
         (run-schedule (saturate (run)))"
    );
    let t = Instant::now();
    e.parse_and_run_program(None, &program).expect("program runs");
    (e.num_tuples(), t.elapsed().as_millis())
}

/// Moves commute as arithmetic. Does a safe macro stay safe when reordered?
/// Returns `(reorderings that end in the same state, reorderings that survive, tried)`.
pub fn reordered_macros(w: &World, len: usize, rng: &mut ChaCha8Rng) -> (usize, usize, usize) {
    let (mut same, mut alive, mut tried) = (0, 0, 0);
    for _ in 0..200 {
        let start = rng.random_range(0..STATES);
        let run = |t: &[usize]| {
            let mut s = start;
            for &m in t {
                if w.kills(s, m) {
                    return None;
                }
                s = step(s, m);
            }
            Some(s)
        };
        let mut t: Vec<usize> = (0..len).map(|_| rng.random_range(0..MOVES)).collect();
        if run(&t).is_none() {
            continue;
        }
        let end = |t: &[usize]| t.iter().fold(start, |s, &m| step(s, m));
        let before = end(&t);
        t.shuffle(rng);
        tried += 1;
        same += usize::from(end(&t) == before);
        alive += usize::from(run(&t).is_some());
    }
    (same, alive, tried)
}
