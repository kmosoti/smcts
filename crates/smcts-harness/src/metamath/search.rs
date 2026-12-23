//! The five baseline arms. One verifier call is charged per proposed state in every arm.

use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};
use smcts_verifier::metamath::semantics::judge;
use smcts_verifier::metamath::{Action, Library, State, Task, Term, Verdict};
use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap};

/// Restart depth of the random policy.
pub const RANDOM_DEPTH: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Arm {
    Random,
    Size,
    SizeRefute,
    Freq,
    FreqRefute,
}

impl Arm {
    pub const ALL: [Self; 5] = [
        Self::Random,
        Self::Size,
        Self::SizeRefute,
        Self::Freq,
        Self::FreqRefute,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Random => "RANDOM",
            Self::Size => "SIZE",
            Self::SizeRefute => "SIZE_REFUTE",
            Self::Freq => "FREQ",
            Self::FreqRefute => "FREQ_REFUTE",
        }
    }

    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.as_str() == s)
    }

    const fn prunes(self) -> bool {
        matches!(self, Self::SizeRefute | Self::FreqRefute)
    }

    const fn uses_frequency(self) -> bool {
        matches!(self, Self::Freq | Self::FreqRefute)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    Solved,
    Budget,
    /// Every reachable state within the size limits was tried.
    Exhausted,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counters {
    pub calls: u32,
    /// Calls whose parent state was live (not already refuted).
    pub from_live: u32,
    /// Of those, calls that produced a refuted state.
    pub live_to_refuted: u32,
    /// Calls spent below a state that was already refuted.
    pub wasted: u32,
    pub unknown: u32,
}

#[derive(Debug, Clone)]
pub struct Outcome {
    pub ending: Ending,
    pub counters: Counters,
    pub path: Vec<Action>,
}

/// Cost of citing each lemma (`-ln` smoothed usage frequency); hypotheses cost 1.
pub type LemmaCosts = [f64];

#[derive(PartialEq)]
struct Entry {
    score: f64,
    seq: u64,
    cost: f64,
    parent: u32,
    action: Action,
}

impl Eq for Entry {}

impl Ord for Entry {
    /// Reversed, so the binary heap pops the lowest score, then the oldest entry.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .score
            .total_cmp(&self.score)
            .then(other.seq.cmp(&self.seq))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct Expanded {
    state: State,
    parent: u32,
    action: Option<Action>,
    cost: f64,
    dead: bool,
}

fn charge(c: &mut Counters, lib: &Library, task: &Task, state: &State, parent_dead: bool) -> bool {
    c.calls += 1;
    if parent_dead {
        c.wasted += 1;
        return true;
    }
    c.from_live += 1;
    match judge(&lib.grammar, &task.hyps, &state.goals) {
        Verdict::Refuted(_) => {
            c.live_to_refuted += 1;
            true
        }
        Verdict::Unknown => {
            c.unknown += 1;
            false
        }
        Verdict::Live => false,
    }
}

#[must_use]
pub fn run(
    arm: Arm,
    lib: &Library,
    task: &Task,
    costs: &LemmaCosts,
    budget: u32,
    seed: u64,
) -> Outcome {
    if arm == Arm::Random {
        random(lib, task, budget, seed)
    } else {
        best_first(arm, lib, task, costs, budget)
    }
}

fn random(lib: &Library, task: &Task, budget: u32, seed: u64) -> Outcome {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut c = Counters::default();
    let root = State::initial(task);
    let root_actions = root.legal(lib, task);
    while c.calls < budget && !root_actions.is_empty() {
        let (mut state, mut dead, mut path) = (root.clone(), false, Vec::new());
        while path.len() < RANDOM_DEPTH && c.calls < budget {
            let later;
            let options = if path.is_empty() {
                &root_actions
            } else {
                later = state.legal(lib, task);
                &later
            };
            if options.is_empty() {
                break;
            }
            let (action, next) = &options[rng.random_range(0..options.len())];
            path.push(*action);
            dead = charge(&mut c, lib, task, &next.state, dead);
            state = next.state.clone();
            if state.is_solved() {
                return Outcome {
                    ending: Ending::Solved,
                    counters: c,
                    path,
                };
            }
        }
    }
    let ending = if root_actions.is_empty() {
        Ending::Exhausted
    } else {
        Ending::Budget
    };
    Outcome {
        ending,
        counters: c,
        path: Vec::new(),
    }
}

fn best_first(arm: Arm, lib: &Library, task: &Task, costs: &LemmaCosts, budget: u32) -> Outcome {
    let mut c = Counters::default();
    let mut nodes = vec![Expanded {
        state: State::initial(task),
        parent: 0,
        action: None,
        cost: 0.0,
        dead: false,
    }];
    let mut heap: BinaryHeap<Entry> = BinaryHeap::new();
    let mut seen: BTreeSet<Vec<Term>> = BTreeSet::from([nodes[0].state.canonical()]);
    let mut seq = 0u64;
    let mut frontier = Some(0u32);
    loop {
        if let Some(at) = frontier.take() {
            let node = &nodes[at as usize];
            for (action, next) in node.state.legal(lib, task) {
                let step = match action {
                    Action::Lemma(i) if arm.uses_frequency() => costs[i as usize],
                    _ => 1.0,
                };
                let cost = node.cost + step;
                heap.push(Entry {
                    score: cost + next.state.size() as f64,
                    seq,
                    cost,
                    parent: at,
                    action,
                });
                seq += 1;
            }
        }
        let ending = match heap.pop() {
            None => Ending::Exhausted,
            Some(_) if c.calls >= budget => Ending::Budget,
            Some(e) => {
                let parent = &nodes[e.parent as usize];
                let Some(next) = parent.state.apply(lib, task, e.action) else {
                    continue;
                };
                // Duplicates are recognised before the verifier is asked, in every arm.
                if !next.state.is_solved() && !seen.insert(next.state.canonical()) {
                    continue;
                }
                let dead = charge(&mut c, lib, task, &next.state, parent.dead);
                let solved = next.state.is_solved();
                if dead && arm.prunes() {
                    continue;
                }
                nodes.push(Expanded {
                    state: next.state,
                    parent: e.parent,
                    action: Some(e.action),
                    cost: e.cost,
                    dead,
                });
                let at = (nodes.len() - 1) as u32;
                if !solved {
                    frontier = Some(at);
                    continue;
                }
                return Outcome {
                    ending: Ending::Solved,
                    counters: c,
                    path: trace(&nodes, at),
                };
            }
        };
        return Outcome {
            ending,
            counters: c,
            path: Vec::new(),
        };
    }
}

fn trace(nodes: &[Expanded], mut at: u32) -> Vec<Action> {
    let mut path = Vec::new();
    while let Some(a) = nodes[at as usize].action {
        path.push(a);
        at = nodes[at as usize].parent;
    }
    path.reverse();
    path
}
