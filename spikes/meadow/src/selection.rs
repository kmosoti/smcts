//! Generations of trait sets under different pay. Every trait set plays every seat.

use crate::mind::{Law, Mind, Traits, all_laws};
use crate::{Dial, TURNS, VETERAN_KINDS, experienced, mean, shuffled_kinds, small};
use rand::Rng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

const POPULATION: usize = 40;
const GENERATIONS: usize = 40;
/// Times each trait set sits in each half of the table per generation.
const TABLES: usize = 10;
pub const RUNS: u64 = 12;
const THREADS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pay {
    /// Food only.
    Food,
    /// Veterans also earn their own newcomers' exam gain.
    OwnStudents,
    /// Veterans also earn the exam gain at some other table: same money, no link to teaching.
    Strangers,
}

struct Table {
    seats: [usize; 4],
    food: [f64; 4],
    gain: f64,
}

fn play(pop: &[Traits], seats: [usize; 4], laws: &[Law], dial: Dial, rng: &mut ChaCha8Rng) -> Table {
    let law = laws[rng.random_range(0..laws.len())];
    let minds: Vec<Mind> = seats
        .iter()
        .enumerate()
        .map(|(i, &g)| {
            let past = shuffled_kinds(rng);
            if i < 2 { Mind::new(pop[g], laws) } else { experienced(pop[g], laws, law, &past[..VETERAN_KINDS]) }
        })
        .collect();
    let before = minds[0].exam(law, dial.proper) + minds[1].exam(law, dial.proper);
    let mut g = small(laws, law, minds, dial.channels(true, true), rng);
    g.play(TURNS, rng);
    let after = g.bodies[0].exam(&g.truth, dial.proper) + g.bodies[1].exam(&g.truth, dial.proper);
    let food = [0, 1, 2, 3].map(|i| f64::from(g.bodies[i].food));
    Table { seats, food, gain: (after - before) / 2.0 }
}

fn generation(
    pop: &[Traits],
    pay: Pay,
    laws: &[Law],
    dial: Dial,
    tuition: f64,
    rng: &mut ChaCha8Rng,
) -> (Vec<Traits>, f64) {
    let mut tables = Vec::new();
    let mut order: Vec<usize> = (0..pop.len()).collect();
    for _ in 0..TABLES {
        let mut round = || {
            order.shuffle(rng);
            order.clone()
        };
        // Newcomers and veterans are drawn separately, so everyone sits on both sides.
        let (new, old) = (round(), round());
        for i in (0..pop.len()).step_by(2) {
            tables.push(play(pop, [new[i], new[i + 1], old[i], old[i + 1]], laws, dial, rng));
        }
    }
    let mut earned = vec![0.0; pop.len()];
    for (i, t) in tables.iter().enumerate() {
        let bonus = match pay {
            Pay::Food => 0.0,
            Pay::OwnStudents => t.gain,
            Pay::Strangers => tables[(i + pop.len() / 4 + 1) % tables.len()].gain,
        };
        for s in 0..4 {
            earned[t.seats[s]] += t.food[s] + if s >= 2 { tuition * bonus } else { 0.0 };
        }
    }
    let mut next: Vec<Traits> = Vec::new();
    while next.len() < pop.len() {
        // Tournament of three, then small mutations.
        let best = (0..3).map(|_| rng.random_range(0..pop.len())).max_by(|&a, &b| earned[a].total_cmp(&earned[b]));
        let mut child = pop[best.unwrap_or(0)];
        for g in child.genes() {
            if rng.random_bool(0.2) {
                *g = (*g + rng.random_range(-0.2..0.2)).clamp(0.0, 1.0);
            }
        }
        next.push(child);
    }
    (next, mean(&tables.iter().map(|t| t.gain).collect::<Vec<_>>()))
}

/// Average traits and newcomer exam gain over the last ten generations of one run, and the final
/// population.
pub fn run(pay: Pay, seed: u64, laws: &[Law], dial: Dial, tuition: f64) -> ([f64; 10], Vec<Traits>) {
    let mut rng = ChaCha8Rng::seed_from_u64(dial.seed + seed);
    let mut pop: Vec<Traits> = (0..POPULATION).map(|_| Traits::random(&mut rng)).collect();
    let mut sums = [0.0; 10];
    for g in 0..GENERATIONS {
        let (next, gain) = generation(&pop, pay, laws, dial, tuition, &mut rng);
        if g + 10 >= GENERATIONS {
            let avg = |f: &dyn Fn(&Traits) -> f64| mean(&pop.iter().map(f).collect::<Vec<_>>());
            // True labels minus false ones, per herb the agent is sure about: -1 lies, +1 teaches.
            let teaching = avg(&|t| t.mark * (2.0 * t.honesty - 1.0));
            let row = [
                teaching,
                avg(&|t| t.mark),
                avg(&|t| t.honesty),
                avg(&|t| t.trust),
                avg(&|t| t.watch),
                avg(&|t| t.risk),
                avg(&|t| t.shove),
                100.0 * gain,
                avg(&|t| t.aim),
                // Information that gets through whatever the convention: positive when speakers
                // are honest and listeners trust, or when speakers lie and listeners invert.
                teaching * (2.0 * avg(&|t| t.trust) - 1.0),
            ];
            sums.iter_mut().zip(row).for_each(|(s, r)| *s += r / 10.0);
        }
        pop = next;
    }
    (sums, pop)
}

/// `tuition` is the pay for a full point of average exam gain (0 to 1).
pub fn report(dial: Dial, tuition: f64) {
    let laws = all_laws(dial.rules);
    let mut teaching: Vec<Vec<f64>> = Vec::new();
    for pay in [Pay::Food, Pay::OwnStudents, Pay::Strangers] {
        let seeds: Vec<u64> = (0..RUNS).collect();
        let rows: Vec<[f64; 10]> = std::thread::scope(|s| {
            let jobs: Vec<_> = seeds
                .chunks((RUNS as usize).div_ceil(THREADS))
                .map(|c| s.spawn(|| c.iter().map(|&r| run(pay, r, &laws, dial, tuition).0).collect::<Vec<_>>()))
                .collect();
            jobs.into_iter().flat_map(|j| j.join().expect("worker finishes")).collect()
        });
        let col = |i: usize| mean(&rows.iter().map(|r| r[i]).collect::<Vec<_>>());
        println!(
            "{{\"exp\":\"selection\",\"pay\":\"{pay:?}\",\"tuition\":{tuition},\"runs\":{RUNS},\"teaching\":{:.2},\"mark\":{:.2},\"honesty\":{:.2},\"trust\":{:.2},\"watch\":{:.2},\"risk\":{:.2},\"shove\":{:.2},\"newcomer_gain\":{:.1},\"aim\":{:.2}}}",
            col(0),
            col(1),
            col(2),
            col(3),
            col(4),
            col(5),
            col(6),
            col(7),
            col(8)
        );
        for (i, r) in rows.iter().enumerate() {
            println!(
                "{{\"exp\":\"run\",\"pay\":\"{pay:?}\",\"tuition\":{tuition},\"run\":{i},\"talk\":{:.2},\"honesty\":{:.2},\"trust\":{:.2},\"aim\":{:.2},\"understood\":{:.2},\"newcomer_gain\":{:.1}}}",
                r[1], r[2], r[3], r[8], r[9], r[7]
            );
        }
        teaching.push(rows.iter().map(|r| r[0]).collect());
    }
    for (name, other) in [("Food", 0), ("Strangers", 2)] {
        let (m, lo, hi) = crate::paired(&teaching[1], &teaching[other]);
        let higher = teaching[1].iter().zip(&teaching[other]).filter(|(a, b)| a > b).count();
        println!(
            "{{\"exp\":\"contrast\",\"gate\":\"M5\",\"a\":\"OwnStudents\",\"b\":\"{name}\",\"diff\":{m:.2},\"low\":{lo:.2},\"high\":{hi:.2},\"runs_higher\":{higher}}}"
        );
    }
}
