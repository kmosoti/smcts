//! Admission of generated worlds: reachable with the demon's help, versus winnable against it.

use crate::world::{Clause, MOVES, STATES, World, step};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use stateright::{Checker, Model, Property};

/// Each fault lets the demon replace a chosen move by the next one in the move list.
pub fn slip(mv: usize) -> usize {
    (mv + 1) % MOVES
}

pub struct Game {
    pub world: World,
    pub faults: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seat {
    pub at: u16,
    pub faults: u8,
    pub dead: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    Move(u8),
    Slipped(u8),
}

impl Model for Game {
    type State = Seat;
    type Action = Act;

    fn init_states(&self) -> Vec<Seat> {
        vec![Seat { at: self.world.start as u16, faults: self.faults, dead: false }]
    }

    fn actions(&self, s: &Seat, out: &mut Vec<Act>) {
        if !s.dead {
            out.extend((0..MOVES as u8).map(Act::Move));
            if s.faults > 0 {
                out.extend((0..MOVES as u8).map(Act::Slipped));
            }
        }
    }

    fn next_state(&self, s: &Seat, a: Act) -> Option<Seat> {
        let (mv, cost) = match a {
            Act::Move(m) => (m as usize, 0),
            Act::Slipped(m) => (slip(m as usize), 1),
        };
        let at = s.at as usize;
        let dead = self.world.kills(at, mv);
        let to = if dead { at } else { step(at, mv) };
        Some(Seat { at: to as u16, faults: s.faults - cost, dead })
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::sometimes("goal", |g: &Self, s: &Seat| !s.dead && s.at as usize == g.world.goal)]
    }
}

/// `stateright`'s witness-existence check.
pub fn reachable(world: &World, faults: u8) -> bool {
    let game = Game { world: world.clone(), faults };
    game.checker().spawn_bfs().join().discovery("goal").is_some()
}

/// Can the inhabitant force the goal whatever the demon does? Least fixpoint of an AND-OR game.
pub fn winnable(w: &World, faults: u8) -> bool {
    let mut below: Vec<bool> = Vec::new();
    for f in 0..=faults {
        let mut win = vec![false; STATES];
        win[w.goal] = true;
        loop {
            let mut grew = false;
            for s in 0..STATES {
                if win[s] {
                    continue;
                }
                win[s] = (0..MOVES).any(|m| {
                    let safe = |m: usize, set: &[bool]| !w.kills(s, m) && set[step(s, m)];
                    safe(m, &win) && (f == 0 || safe(slip(m), &below))
                });
                grew |= win[s];
            }
            if !grew {
                break;
            }
        }
        below = win;
    }
    below[w.start]
}

pub fn mutate(w: &World, rng: &mut ChaCha8Rng) -> World {
    let mut hazards = w.hazards.clone();
    match rng.random_range(0..3) {
        0 => hazards.push(Clause::random(rng)),
        1 if hazards.len() > 1 => {
            hazards.swap_remove(rng.random_range(0..hazards.len()));
        }
        _ => {
            let i = rng.random_range(0..hazards.len());
            hazards[i] = Clause::random(rng);
        }
    }
    World::new(hazards, w.start, w.goal)
}

/// A two-node loop that never reaches its goal, for the liveness check.
pub struct Pacing;

impl Model for Pacing {
    type State = u8;
    type Action = ();

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, _: &u8, out: &mut Vec<()>) {
        out.push(());
    }

    fn next_state(&self, s: &u8, (): ()) -> Option<u8> {
        Some(1 - s)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("arrives", |_, s| *s == 2)]
    }
}

/// True when `stateright` reports the obvious violation (pacing forever never arrives).
pub fn liveness_catches_pacing() -> bool {
    Pacing.checker().spawn_bfs().join().discovery("arrives").is_some()
}
