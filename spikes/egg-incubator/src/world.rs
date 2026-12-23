//! A hidden-hazard world: five registers modulo five, ten moves, and lethal `(condition, move)`
//! pairs the inhabitant can only discover by dying.

use rand::Rng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;

pub const REGS: usize = 5;
pub const BASE: usize = 5;
pub const STATES: usize = BASE.pow(REGS as u32);
pub const MOVES: usize = 2 * REGS;

/// A set of `(register, value)` conditions plus a move: used for true hazards and for beliefs.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Clause {
    pub when: Vec<(usize, usize)>,
    pub mv: usize,
}

#[derive(Clone, Debug)]
pub struct World {
    pub hazards: Vec<Clause>,
    pub lethal: Vec<bool>,
    pub start: usize,
    pub goal: usize,
}

pub fn digit(s: usize, r: usize) -> usize {
    s / BASE.pow(r as u32) % BASE
}

pub fn with_digit(s: usize, r: usize, v: usize) -> usize {
    s - digit(s, r) * BASE.pow(r as u32) + v * BASE.pow(r as u32)
}

pub fn step(s: usize, mv: usize) -> usize {
    let r = mv / 2;
    let d = if mv.is_multiple_of(2) { 1 } else { BASE - 1 };
    with_digit(s, r, (digit(s, r) + d) % BASE)
}

impl Clause {
    pub fn covers(&self, s: usize, mv: usize) -> bool {
        self.mv == mv && self.when.iter().all(|&(r, v)| digit(s, r) == v)
    }

    pub fn random(rng: &mut ChaCha8Rng) -> Self {
        let mut regs: Vec<usize> = (0..REGS).collect();
        regs.shuffle(rng);
        let mut when: Vec<_> = regs[..2].iter().map(|&r| (r, rng.random_range(0..BASE))).collect();
        when.sort_unstable();
        Self { when, mv: rng.random_range(0..MOVES) }
    }

    pub fn exact(s: usize, mv: usize) -> Self {
        Self { when: (0..REGS).map(|r| (r, digit(s, r))).collect(), mv }
    }
}

impl World {
    pub fn new(hazards: Vec<Clause>, start: usize, goal: usize) -> Self {
        let mut lethal = vec![false; STATES * MOVES];
        for h in &hazards {
            for s in 0..STATES {
                lethal[s * MOVES + h.mv] |= h.covers(s, h.mv);
            }
        }
        Self { hazards, lethal, start, goal }
    }

    pub fn random(rng: &mut ChaCha8Rng, shared: &[Clause], local: usize) -> Self {
        let mut hazards = shared.to_vec();
        hazards.extend((0..local).map(|_| Clause::random(rng)));
        let start = rng.random_range(0..STATES);
        // Every register differs, so the shortest life has at least five moves.
        let goal = (0..REGS).fold(0, |g, r| with_digit(g, r, (digit(start, r) + rng.random_range(1..BASE)) % BASE));
        Self::new(hazards, start, goal)
    }

    pub fn kills(&self, s: usize, mv: usize) -> bool {
        self.lethal[s * MOVES + mv]
    }
}
