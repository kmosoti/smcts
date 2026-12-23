//! Usage: `egg-incubator <ratchet|band|shrink|donors|soul>`. Seeds are fixed, output is JSON lines.

mod band;
mod donors;
mod life;
mod soul;
mod world;

use life::{Biography, Memory, Soul, live, memoryless_solves};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use std::time::Instant;
use world::{BASE, Clause, World};

const FAMILIES: u64 = 40;
const WORLDS: usize = 12;
const THREADS: u64 = 4;

fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len().max(1) as f64
}

/// 95% bootstrap interval of the mean, resampling families.
fn interval(xs: &[f64]) -> (f64, f64) {
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let mut means: Vec<f64> = (0..2000)
        .map(|_| (0..xs.len()).map(|_| xs[rng.random_range(0..xs.len())]).sum::<f64>() / xs.len() as f64)
        .collect();
    means.sort_by(f64::total_cmp);
    (means[50], means[1949])
}

/// Worlds in one family share `shared` hazards; each adds `local` of its own. Only worlds with a
/// safe route are used.
fn family(seed: u64, shared: usize, local: usize) -> Vec<World> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let common: Vec<Clause> = (0..shared).map(|_| Clause::random(&mut rng)).collect();
    let mut out = Vec::new();
    while out.len() < WORLDS {
        let w = World::random(&mut rng, &common, local);
        if band::winnable(&w, 0) {
            out.push(w);
        }
    }
    out
}

fn ratchet() {
    for (shared, local) in [(60, 20), (40, 40), (0, 80)] {
        for tries in [1, BASE - 1] {
            let one = |f: u64| -> Vec<Vec<Biography>> {
                let worlds = family(f, shared, local);
                let arm = |&memory: &Memory| {
                    let mut soul = Soul::default();
                    let mut rng = ChaCha8Rng::seed_from_u64(1000 + f);
                    worlds.iter().map(|w| live(w, memory, tries, &mut soul, &mut rng)).collect()
                };
                Memory::ALL.iter().map(arm).collect()
            };
            // Results are joined in family order, so output does not depend on scheduling.
            let families: Vec<u64> = (0..FAMILIES).collect();
            let by_family: Vec<Vec<Vec<Biography>>> = std::thread::scope(|s| {
                let chunks = families.chunks(FAMILIES.div_ceil(THREADS) as usize);
                let jobs: Vec<_> = chunks.map(|c| s.spawn(|| c.iter().map(|&f| one(f)).collect::<Vec<_>>())).collect();
                jobs.into_iter().flat_map(|j| j.join().expect("worker finishes")).collect()
            });
            let per_arm: Vec<Vec<&Vec<Biography>>> =
                (0..Memory::ALL.len()).map(|a| by_family.iter().map(|arms| &arms[a]).collect()).collect();
            // The first world of each family is excluded: nothing can have been carried yet.
            let metric = |a: usize, g: &dyn Fn(&Biography) -> f64| -> Vec<f64> {
                per_arm[a].iter().map(|lives| mean(&lives[1..].iter().map(g).collect::<Vec<_>>())).collect()
            };
            let calls = |a| metric(a, &|b| b.calls as f64);
            for (a, memory) in Memory::ALL.iter().enumerate() {
                let all = || per_arm[a].iter().copied().flatten();
                let clauses: usize = all().map(|b| b.clauses).sum();
                let broad: usize = all().map(|b| b.overbroad).sum();
                let diff: Vec<f64> = calls(a).iter().zip(calls(2)).map(|(x, y)| x - y).collect();
                let (lo, hi) = interval(&diff);
                println!(
                    "{{\"exp\":\"ratchet\",\"shared\":{shared},\"local\":{local},\"tries\":{tries},\"memory\":\"{memory:?}\",\"solved\":{:.3},\"gave_up\":{:.3},\"calls\":{:.1},\"deaths\":{:.1},\"overbroad\":{:.3},\"calls_minus_shrunk\":[{:.1},{lo:.1},{hi:.1}]}}",
                    mean(&metric(a, &|b| f64::from(u8::from(b.solved)))),
                    mean(&metric(a, &|b| f64::from(u8::from(b.gave_up)))),
                    mean(&calls(a)),
                    mean(&metric(a, &|b| b.deaths as f64)),
                    broad as f64 / clauses.max(1) as f64,
                    mean(&diff),
                );
            }
        }
    }
}

fn admission() {
    println!("{{\"exp\":\"liveness\",\"stateright_catches_pacing\":{}}}", band::liveness_catches_pacing());
    for hazards in [40, 80, 120, 160] {
        for faults in [0u8, 1, 2] {
            let mut rng = ChaCha8Rng::seed_from_u64(77);
            let (mut reach, mut win, mut wrong, mut easy) = (0, 0, 0, 0);
            let (mut t_reach, mut t_win) = (0u128, 0u128);
            const N: usize = 200;
            for _ in 0..N {
                let w = World::random(&mut rng, &[], hazards);
                let t = Instant::now();
                let r = band::reachable(&w, faults);
                t_reach += t.elapsed().as_micros();
                let t = Instant::now();
                let v = band::winnable(&w, faults);
                t_win += t.elapsed().as_micros();
                reach += usize::from(r);
                win += usize::from(v);
                // With no faults the two questions coincide, so the checkers must agree.
                wrong += usize::from(if faults == 0 { r != v } else { v && !r });
                easy += usize::from(v && memoryless_solves(&w, 100, &mut rng));
            }
            println!(
                "{{\"exp\":\"admission\",\"hazards\":{hazards},\"faults\":{faults},\"worlds\":{N},\"reachable\":{reach},\"winnable\":{win},\"memoryless_solves\":{easy},\"disagreements\":{wrong},\"reachable_us\":{},\"winnable_us\":{}}}",
                t_reach / N as u128,
                t_win / N as u128
            );
        }
    }
    // An architect that keeps any admitted mutation costing the inhabitant at least as much.
    for (name, use_game) in [("sometimes", false), ("winnable", true)] {
        let (mut lost, mut cost, mut start_cost) = (0, Vec::new(), Vec::new());
        for run in 0..20u64 {
            let mut rng = ChaCha8Rng::seed_from_u64(500 + run);
            let admit = |w: &World| {
                if use_game { band::winnable(w, 1) } else { band::reachable(w, 1) }
            };
            let price = |w: &World| {
                let mut r = ChaCha8Rng::seed_from_u64(9);
                live(w, Memory::Shrunk, BASE - 1, &mut Soul::default(), &mut r).calls
            };
            let mut w = loop {
                let w = World::random(&mut rng, &[], 60);
                if band::winnable(&w, 1) {
                    break w;
                }
            };
            let mut p = price(&w);
            start_cost.push(p as f64);
            for _ in 0..200 {
                let next = band::mutate(&w, &mut rng);
                let q = price(&next);
                if q >= p && admit(&next) {
                    (w, p) = (next, q);
                }
            }
            lost += usize::from(!band::winnable(&w, 1));
            cost.push(p as f64);
        }
        println!(
            "{{\"exp\":\"architect\",\"band\":\"{name}\",\"runs\":20,\"unwinnable_at_end\":{lost},\"calls_start\":{:.0},\"calls_end\":{:.0}}}",
            mean(&start_cost),
            mean(&cost)
        );
    }
}

fn shrinking() {
    let mut rng = ChaCha8Rng::seed_from_u64(3);
    let mut rows = Vec::new();
    while rows.len() < 500 {
        let w = World::random(&mut rng, &[], 30);
        rows.extend(donors::shrink_death(&w, &mut rng));
    }
    let col = |f: &dyn Fn(&donors::ShrinkRow) -> usize| mean(&rows.iter().map(|r| f(r) as f64).collect::<Vec<_>>());
    println!(
        "{{\"exp\":\"shrink\",\"deaths\":{},\"recorded\":{:.1},\"proptest_len\":{:.1},\"proptest_replays\":{:.1},\"greedy_len\":{:.1},\"greedy_replays\":{:.1},\"conditions\":{:.2},\"interventions\":{:.1}}}",
        rows.len(),
        col(&|r| r.recorded),
        col(&|r| r.proptest_len),
        col(&|r| r.proptest_replays),
        col(&|r| r.ddmin_len),
        col(&|r| r.ddmin_replays),
        col(&|r| r.conditions),
        col(&|r| r.interventions),
    );
}

fn grafts() {
    let mut rng = ChaCha8Rng::seed_from_u64(5);
    for n in [50, 500, 5000] {
        let clauses: Vec<Clause> = (0..n)
            .map(|_| {
                let mut c = Clause::random(&mut rng);
                // Three conditions, so large stores do not simply ban everything.
                let r = (0..world::REGS).find(|r| c.when.iter().all(|w| w.0 != *r));
                c.when.extend(r.map(|r| (r, rng.random_range(0..BASE))));
                c
            })
            .collect();
        let (wrong, sat, scan) = donors::nogood_lookup(&clauses, 5000, &mut rng);
        println!(
            "{{\"exp\":\"nogood_lookup\",\"clauses\":{n},\"disagreements\":{wrong},\"varisat_ns\":{sat},\"scan_ns\":{scan}}}"
        );
    }
    for n in [4, 6, 8, 10, 12] {
        let (tuples, ms) = donors::saturate_moves(n);
        println!("{{\"exp\":\"saturate\",\"moves\":{n},\"tuples\":{tuples},\"ms\":{ms}}}");
    }
    let (mut same, mut alive, mut tried) = (0, 0, 0);
    for _ in 0..50 {
        let w = World::random(&mut rng, &[], 60);
        let (a, b, c) = donors::reordered_macros(&w, 6, &mut rng);
        (same, alive, tried) = (same + a, alive + b, tried + c);
    }
    println!("{{\"exp\":\"reordered_macros\",\"tried\":{tried},\"same_end_state\":{same},\"still_safe\":{alive}}}");
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("ratchet") => ratchet(),
        Some("band") => admission(),
        Some("shrink") => shrinking(),
        Some("donors") => grafts(),
        Some("soul") => soul::report(),
        _ => eprintln!("usage: egg-incubator <ratchet|band|shrink|donors|soul>"),
    }
}
