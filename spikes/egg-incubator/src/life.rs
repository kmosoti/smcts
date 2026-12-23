//! Successive lives in one world, and what survives a death.

use crate::world::{BASE, Clause, MOVES, REGS, STATES, World, digit, step, with_digit};
use rand::Rng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    /// Nothing survives death.
    Wiped,
    /// The exact fatal `(state, move)` survives, within this world.
    Raw,
    /// The fatal condition is minimised by interventions first, within this world.
    Shrunk,
    /// As `Shrunk`, and clauses from earlier worlds stay hard bans.
    CarryHard,
    /// As `Shrunk`, and clauses from earlier worlds are penalties, dropped when contradicted.
    CarrySoft,
}

impl Memory {
    pub const ALL: [Self; 5] = [Self::Wiped, Self::Raw, Self::Shrunk, Self::CarryHard, Self::CarrySoft];
}

/// What persists between worlds.
#[derive(Default)]
pub struct Soul {
    pub clauses: Vec<Clause>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Biography {
    pub solved: bool,
    /// Every query to the world: moves taken plus shrinking interventions.
    pub calls: usize,
    pub deaths: usize,
    /// The planner believes no route exists.
    pub gave_up: bool,
    pub clauses: usize,
    /// Learned clauses that also ban at least one harmless `(state, move)`.
    pub overbroad: usize,
}

pub const MAX_CALLS: usize = 1000;
const SOFT_PENALTY: u32 = 4;

/// Fewest moves to `goal` ignoring hazards: an admissible estimate for A*.
fn distance(s: usize, goal: usize) -> u32 {
    (0..REGS)
        .map(|r| {
            let d = (digit(s, r) + BASE - digit(goal, r)) % BASE;
            d.min(BASE - d) as u32
        })
        .sum()
}

/// Cheapest route by moves plus penalties (A*). Ties are broken at random.
fn plan(w: &World, hard: &[bool], soft: &[bool], rng: &mut ChaCha8Rng) -> Option<Vec<usize>> {
    let mut order: Vec<usize> = (0..MOVES).collect();
    let mut dist = vec![u32::MAX; STATES];
    let mut from = vec![(0usize, 0usize); STATES];
    let mut heap = BinaryHeap::from([Reverse((distance(w.start, w.goal), 0u32, 0u32, w.start))]);
    dist[w.start] = 0;
    while let Some(Reverse((_, _, d, s))) = heap.pop() {
        if s == w.goal {
            let (mut path, mut at) = (Vec::new(), s);
            while at != w.start {
                path.push(from[at].1);
                at = from[at].0;
            }
            path.reverse();
            return Some(path);
        }
        if d > dist[s] {
            continue;
        }
        order.shuffle(rng);
        for &mv in &order {
            let edge = s * MOVES + mv;
            if hard[edge] {
                continue;
            }
            let (to, nd) = (step(s, mv), d + 1 + SOFT_PENALTY * u32::from(soft[edge]));
            if nd < dist[to] {
                dist[to] = nd;
                from[to] = (s, mv);
                heap.push(Reverse((nd + distance(to, w.goal), rng.random(), nd, to)));
            }
        }
    }
    None
}

/// Drop each condition whose change does not save the inhabitant. `tries` other values are
/// tested per register, so the result is evidence and not a proof.
pub fn shrink(w: &World, s: usize, mv: usize, tries: usize, calls: &mut usize, rng: &mut ChaCha8Rng) -> Clause {
    let mut c = Clause::exact(s, mv);
    for r in 0..REGS {
        let mut others: Vec<usize> = (0..BASE).filter(|&v| v != digit(s, r)).collect();
        others.shuffle(rng);
        let irrelevant = others[..tries].iter().all(|&v| {
            *calls += 1;
            w.kills(with_digit(s, r, v), mv)
        });
        if irrelevant {
            c.when.retain(|&(x, _)| x != r);
        }
    }
    c
}

fn paint(mask: &mut [bool], c: &Clause) {
    for s in 0..STATES {
        mask[s * MOVES + c.mv] |= c.covers(s, c.mv);
    }
}

pub fn overbroad(w: &World, c: &Clause) -> bool {
    (0..STATES).any(|s| c.covers(s, c.mv) && !w.kills(s, c.mv))
}

pub fn live(w: &World, memory: Memory, tries: usize, soul: &mut Soul, rng: &mut ChaCha8Rng) -> Biography {
    let mut b = Biography::default();
    let (mut hard, mut soft) = (vec![false; STATES * MOVES], vec![false; STATES * MOVES]);
    for c in &soul.clauses {
        paint(if memory == Memory::CarryHard { &mut hard } else { &mut soft }, c);
    }
    'lives: while b.calls < MAX_CALLS {
        let Some(route) = plan(w, &hard, &soft, rng) else {
            b.gave_up = true;
            break;
        };
        let mut s = w.start;
        for mv in route {
            b.calls += 1;
            let edge = s * MOVES + mv;
            if !w.kills(s, mv) {
                if soft[edge] {
                    // Surviving a warned-about move falsifies every clause that warned.
                    soul.clauses.retain(|c| !c.covers(s, mv));
                    soft.fill(false);
                    soul.clauses.iter().for_each(|c| paint(&mut soft, c));
                }
                s = step(s, mv);
                continue;
            }
            b.deaths += 1;
            if memory != Memory::Wiped {
                let c = if memory == Memory::Raw {
                    Clause::exact(s, mv)
                } else {
                    shrink(w, s, mv, tries, &mut b.calls, rng)
                };
                b.clauses += 1;
                b.overbroad += usize::from(overbroad(w, &c));
                paint(&mut hard, &c);
                if matches!(memory, Memory::CarryHard | Memory::CarrySoft) && !soul.clauses.contains(&c) {
                    soul.clauses.push(c);
                }
            }
            continue 'lives;
        }
        b.solved = true;
        break;
    }
    b
}

/// A policy with no memory at all: uniform random moves. Used by the admission band.
pub fn memoryless_solves(w: &World, lives: usize, rng: &mut ChaCha8Rng) -> bool {
    (0..lives).any(|_| {
        let mut s = w.start;
        for _ in 0..40 {
            let mv = rng.random_range(0..MOVES);
            if w.kills(s, mv) {
                return false;
            }
            s = step(s, mv);
            if s == w.goal {
                return true;
            }
        }
        false
    })
}
