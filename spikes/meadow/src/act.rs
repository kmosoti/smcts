//! What a body can do, the hand-made rules for choosing it, and the seat a learned pilot fills.

use crate::game::{Game, Herb, SIGHT, Tile};
use crate::mind::{Law, poisonous};
use rand::Rng;
use rand_chacha::ChaCha8Rng;

pub const STEPS: [Tile; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// Slots a learned pilot chooses from: four steps, eat, talk, wait.
#[cfg(feature = "instinct")]
pub const MOVES: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Step(Tile),
    Eat,
    /// Label the herb underfoot.
    Mark {
        said: bool,
    },
    /// Tell `ear` that `kind` in `region` is dangerous or not. `truth` is what the speaker thinks.
    Tell {
        ear: usize,
        region: usize,
        kind: usize,
        truth: bool,
        said: bool,
    },
    Wait,
}

fn walk(a: Tile, b: Tile) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn settled(p: f64) -> bool {
    !(0.02..=0.98).contains(&p)
}

impl Game {
    /// Chance `who` gives to this herb being poisonous.
    pub fn danger(&self, who: usize, h: &Herb) -> f64 {
        self.bodies[who].minds[self.map.region(h.at)].poison[h.kind]
    }

    /// The hand-made player.
    pub fn choose(&self, who: usize, rng: &mut ChaCha8Rng) -> Act {
        let (me, at) = (&self.bodies[who], self.bodies[who].at);
        let traits = me.minds[0].traits;
        if self.channels.talk
            && let Some(act) = self.speech(who, false, rng)
        {
            return act;
        }
        if let Some(i) = self.herb_at(at) {
            let p = self.danger(who, &self.herbs[i]);
            let unmarked = self.herbs[i].label.is_none();
            if self.channels.labels && settled(p) && unmarked && rng.random_bool(traits.mark) {
                return Act::Mark { said: (p > 0.5) == rng.random_bool(traits.honesty) };
            }
            if p <= traits.risk {
                return Act::Eat;
            }
        }
        // A herb too far to make out is worth walking up to.
        let fine = |h: &Herb| !me.known.contains(&h.id) || self.danger(who, h) <= traits.risk;
        let seen = self.herbs_near(at, SIGHT);
        let wanted = seen.iter().map(|&i| &self.herbs[i]).filter(|h| h.at != at && fine(h));
        let goal = wanted.min_by_key(|h| (walk(h.at, at), h.id)).map(|h| h.at);
        Act::Step(match goal {
            Some(g) if g.0 != at.0 && (g.1 == at.1 || rng.random_bool(0.5)) => ((g.0 - at.0).signum(), 0),
            Some(g) => (0, (g.1 - at.1).signum()),
            None => STEPS[rng.random_range(0..4)],
        })
    }

    /// Something to tell one neighbour about one kind, if there is anything. Unless `eager`, the
    /// speaker's `mark` trait decides whether it feels like talking.
    pub fn speech(&self, who: usize, eager: bool, rng: &mut ChaCha8Rng) -> Option<Act> {
        let me = &self.bodies[who];
        let traits = me.minds[0].traits;
        let mut ears = self.bodies_near(me.at, 1);
        ears.retain(|&i| i != who);
        if ears.is_empty() || !(eager || rng.random_bool(traits.mark)) {
            return None;
        }
        let ear = ears[rng.random_range(0..ears.len())];
        let choice = if rng.random_bool(traits.aim) {
            self.most_useful(who, ear)
        } else {
            let sure: Vec<_> =
                me.minds.iter().enumerate().flat_map(|(r, m)| m.sure().map(move |(k, d)| (r, k, d))).collect();
            (!sure.is_empty()).then(|| sure[rng.random_range(0..sure.len())])
        };
        let (region, kind, truth) = choice?;
        Some(Act::Tell { ear, region, kind, truth, said: truth == rng.random_bool(traits.honesty) })
    }

    /// The settled fact, from any region, that would rule out most of what `ear` may still believe.
    fn most_useful(&self, who: usize, ear: usize) -> Option<(usize, usize, bool)> {
        let me = &self.bodies[who];
        let mut best = None;
        for (region, mind) in me.minds.iter().enumerate() {
            let model = me.models.get(&(ear, region));
            let left: Vec<Law> =
                self.laws.iter().enumerate().filter(|(i, _)| model.is_none_or(|m| m[*i])).map(|(_, l)| *l).collect();
            for (kind, danger) in mind.sure() {
                let removed = left.iter().filter(|l| poisonous(**l, kind) != danger).count();
                if removed > 0 && best.is_none_or(|(most, _)| removed >= most) {
                    best = Some((removed, (region, kind, danger)));
                }
            }
        }
        best.map(|(_, fact)| fact)
    }

    pub fn perform(&mut self, who: usize, act: Act, rng: &mut ChaCha8Rng) {
        match act {
            Act::Step(step) => self.go(who, step, rng),
            Act::Eat => {
                if let Some(i) = self.herb_at(self.bodies[who].at) {
                    self.eat(who, i, rng);
                }
            }
            Act::Mark { said } => {
                if let Some(i) = self.herb_at(self.bodies[who].at) {
                    self.herbs[i].label = Some((said, who));
                    self.bodies[who].labels += 1;
                }
            }
            Act::Tell { ear, region, kind, truth, said } => {
                self.assume(who, ear, region, kind, truth);
                self.bodies[ear].minds[region].hear(&self.laws, kind, said);
                self.bodies[who].labels += 1;
            }
            Act::Wait => {}
        }
    }
}
