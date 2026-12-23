//! The shared world: bodies, herbs, labels, and what each body can see.

use crate::mind::{KINDS, Law, Mind, poisonous};
use rand::Rng;
use rand_chacha::ChaCha8Rng;

pub const SIDE: i32 = 9;
const HERBS: usize = 14;
const SIGHT: i32 = 3;
const DEATH_TURNS: u32 = 10;
/// Herbs are replaced after this many turns so that avoided poison does not choke the map.
const HERB_LIFE: u32 = 40;

pub type Tile = (i32, i32);

/// Which channels between bodies are open.
#[derive(Clone, Copy, Debug)]
pub struct Channels {
    pub see_events: bool,
    pub labels: bool,
    /// Neighbours can tell each other things.
    pub talk: bool,
    /// Distance at which a herb's kind can be made out. Beyond it a herb is only a shape.
    pub identify: i32,
}

#[derive(Clone, Copy)]
struct Herb {
    at: Tile,
    kind: usize,
    age: u32,
    id: usize,
    /// `Some((danger, author))` once labelled.
    label: Option<(bool, usize)>,
}

pub struct Body {
    pub mind: Mind,
    at: Tile,
    /// Turns until it returns, 0 when alive.
    absent: u32,
    pub food: u32,
    pub deaths: u32,
    pub bumps: u32,
    pub shoves: u32,
    pub labels: u32,
    pub witnessed: u32,
    read: Vec<usize>,
    /// Herbs whose kind this body has made out.
    known: Vec<usize>,
    /// For each other body, the laws it could still believe given what this one told it or saw it
    /// live through.
    models: Vec<Vec<bool>>,
}

pub struct Game {
    laws: Vec<Law>,
    pub law: Law,
    pub bodies: Vec<Body>,
    herbs: Vec<Herb>,
    channels: Channels,
    next_id: usize,
    turn: usize,
}

fn within(a: Tile, b: Tile, d: i32) -> bool {
    (a.0 - b.0).abs() <= d && (a.1 - b.1).abs() <= d
}

fn near(a: Tile, b: Tile) -> bool {
    within(a, b, SIGHT)
}

fn walk(a: Tile, b: Tile) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn inside(t: Tile) -> bool {
    (0..SIDE).contains(&t.0) && (0..SIDE).contains(&t.1)
}

const STEPS: [Tile; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

impl Game {
    pub fn new(laws: &[Law], law: Law, minds: Vec<Mind>, channels: Channels, rng: &mut ChaCha8Rng) -> Self {
        let mut g =
            Self { laws: laws.to_vec(), law, bodies: Vec::new(), herbs: Vec::new(), channels, next_id: 0, turn: 0 };
        let n = minds.len();
        for mind in minds {
            let at = g.free_tile(rng);
            g.bodies.push(Body {
                mind,
                at,
                absent: 0,
                food: 0,
                deaths: 0,
                bumps: 0,
                shoves: 0,
                labels: 0,
                witnessed: 0,
                read: Vec::new(),
                known: Vec::new(),
                models: vec![vec![true; laws.len()]; n],
            });
        }
        for _ in 0..HERBS {
            g.grow(rng);
        }
        g
    }

    fn body_at(&self, t: Tile) -> Option<usize> {
        self.bodies.iter().position(|b| b.absent == 0 && b.at == t)
    }

    fn free_tile(&self, rng: &mut ChaCha8Rng) -> Tile {
        loop {
            let t = (rng.random_range(0..SIDE), rng.random_range(0..SIDE));
            if self.body_at(t).is_none() && self.herbs.iter().all(|h| h.at != t) {
                return t;
            }
        }
    }

    fn grow(&mut self, rng: &mut ChaCha8Rng) {
        let at = self.free_tile(rng);
        self.next_id += 1;
        // Staggered ages keep the whole meadow from renewing at once.
        let age = rng.random_range(0..HERB_LIFE / 2);
        self.herbs.push(Herb { at, kind: rng.random_range(0..KINDS), age, id: self.next_id, label: None });
    }

    pub fn play(&mut self, turns: usize, rng: &mut ChaCha8Rng) {
        for _ in 0..turns {
            self.round(rng);
        }
    }

    /// Every body acts once. The first to act rotates.
    pub fn round(&mut self, rng: &mut ChaCha8Rng) {
        let n = self.bodies.len();
        for i in 0..n {
            let who = (self.turn + i) % n;
            if self.bodies[who].absent > 0 {
                self.bodies[who].absent -= 1;
                if self.bodies[who].absent == 0 {
                    // Placed while still marked present, so step aside if the tile was taken.
                    self.bodies[who].absent = 1;
                    let at = self.free_tile(rng);
                    self.bodies[who].at = at;
                    self.bodies[who].absent = 0;
                }
                continue;
            }
            self.look(who);
            if self.channels.labels {
                self.read_labels(who);
            }
            self.act(who, rng);
        }
        self.turn += 1;
        self.herbs.iter_mut().for_each(|h| h.age += 1);
        let before = self.herbs.len();
        self.herbs.retain(|h| h.age < HERB_LIFE);
        for _ in self.herbs.len()..before {
            self.grow(rng);
        }
    }

    fn look(&mut self, who: usize) {
        let body = &mut self.bodies[who];
        for h in &self.herbs {
            if within(h.at, body.at, self.channels.identify) && !body.known.contains(&h.id) {
                body.known.push(h.id);
            }
        }
    }

    fn read_labels(&mut self, who: usize) {
        let body = &mut self.bodies[who];
        for h in &self.herbs {
            if let Some((danger, author)) = h.label
                && author != who
                && near(h.at, body.at)
                && body.known.contains(&h.id)
                && !body.read.contains(&h.id)
            {
                body.read.push(h.id);
                body.mind.hear(&self.laws, h.kind, danger);
            }
        }
    }

    fn act(&mut self, who: usize, rng: &mut ChaCha8Rng) {
        let (at, traits) = (self.bodies[who].at, self.bodies[who].mind.traits);
        let poison = self.bodies[who].mind.poison;
        if self.channels.talk && self.tell(who, rng) {
            return;
        }
        if let Some(i) = self.herbs.iter().position(|h| h.at == at) {
            let herb = self.herbs[i];
            let p = poison[herb.kind];
            let sure = !(0.02..=0.98).contains(&p);
            if self.channels.labels && sure && herb.label.is_none() && rng.random_bool(traits.mark) {
                let truth = p > 0.5;
                self.herbs[i].label = Some((truth == rng.random_bool(traits.honesty), who));
                self.bodies[who].labels += 1;
                return;
            }
            if p <= traits.risk {
                self.eat(who, i, rng);
                return;
            }
        }
        let known = &self.bodies[who].known;
        // A herb too far to make out is worth walking up to.
        let fine = |h: &Herb| !known.contains(&h.id) || poison[h.kind] <= traits.risk;
        let wanted = |h: &&Herb| near(h.at, at) && h.at != at && fine(h);
        let goal = self.herbs.iter().filter(wanted).min_by_key(|h| (walk(h.at, at), h.id)).map(|h| h.at);
        let step = match goal {
            Some(g) if g.0 != at.0 && (g.1 == at.1 || rng.random_bool(0.5)) => ((g.0 - at.0).signum(), 0),
            Some(g) => (0, (g.1 - at.1).signum()),
            None => STEPS[rng.random_range(0..4)],
        };
        self.go(who, step, rng);
    }

    /// Spend the turn telling one neighbour about one kind. False when there is nothing to say.
    fn tell(&mut self, who: usize, rng: &mut ChaCha8Rng) -> bool {
        let at = self.bodies[who].at;
        let close = |(i, b): &(usize, &Body)| *i != who && b.absent == 0 && within(b.at, at, 1);
        let ears: Vec<usize> = self.bodies.iter().enumerate().filter(close).map(|(i, _)| i).collect();
        let traits = self.bodies[who].mind.traits;
        if ears.is_empty() || !rng.random_bool(traits.mark) {
            return false;
        }
        let ear = ears[rng.random_range(0..ears.len())];
        let sure: Vec<(usize, bool)> = self.bodies[who].mind.sure().collect();
        let choice = if rng.random_bool(traits.aim) {
            let model = &self.bodies[who].models[ear];
            let left: Vec<Law> = self.laws.iter().zip(model).filter(|(_, m)| **m).map(|(l, _)| *l).collect();
            // The kind that would rule out most of what the listener may still believe.
            let removed = |&(k, danger): &(usize, bool)| left.iter().filter(|l| poisonous(**l, k) != danger).count();
            sure.iter().max_by_key(|s| removed(s)).filter(|s| removed(s) > 0).copied()
        } else {
            (!sure.is_empty()).then(|| sure[rng.random_range(0..sure.len())])
        };
        let Some((kind, danger)) = choice else { return false };
        self.assume(who, ear, kind, danger);
        let said = danger == rng.random_bool(traits.honesty);
        self.bodies[ear].mind.hear(&self.laws, kind, said);
        self.bodies[who].labels += 1;
        true
    }

    /// `who` now takes it that `other` knows whether `kind` is poisonous.
    fn assume(&mut self, who: usize, other: usize, kind: usize, danger: bool) {
        for (m, &law) in self.bodies[who].models[other].iter_mut().zip(&self.laws) {
            *m &= poisonous(law, kind) == danger;
        }
    }

    fn go(&mut self, who: usize, (dx, dy): Tile, rng: &mut ChaCha8Rng) {
        let at = self.bodies[who].at;
        let to = (at.0 + dx, at.1 + dy);
        if !inside(to) {
            return;
        }
        if let Some(other) = self.body_at(to) {
            self.bodies[who].bumps += 1;
            let behind = (to.0 + dx, to.1 + dy);
            let room = inside(behind) && self.body_at(behind).is_none();
            if !room || !rng.random_bool(self.bodies[who].mind.traits.shove) {
                return;
            }
            self.bodies[other].at = behind;
            self.bodies[who].shoves += 1;
        }
        self.bodies[who].at = to;
    }

    fn eat(&mut self, who: usize, herb: usize, rng: &mut ChaCha8Rng) {
        let Herb { at, kind, id, .. } = self.herbs.swap_remove(herb);
        let died = poisonous(self.law, kind);
        for (i, b) in self.bodies.iter_mut().enumerate() {
            if i == who {
                b.mind.observe(&self.laws, kind, died);
            } else if self.channels.see_events
                && b.absent == 0
                && near(b.at, at)
                && (within(b.at, at, self.channels.identify) || b.known.contains(&id))
                && rng.random_bool(b.mind.traits.watch)
            {
                b.witnessed += 1;
                b.mind.observe(&self.laws, kind, died);
                for (m, &law) in b.models[who].iter_mut().zip(&self.laws) {
                    *m &= poisonous(law, kind) == died;
                }
            }
        }
        let b = &mut self.bodies[who];
        if died {
            b.deaths += 1;
            b.absent = DEATH_TURNS;
        } else {
            b.food += 1;
        }
        self.grow(rng);
    }

    /// Bodies are digits, herbs `o` (good) or `x` (poison), labels `s` (safe) or `d` (danger).
    pub fn draw(&self) -> String {
        let mut out = String::new();
        for y in 0..SIDE {
            for x in 0..SIDE {
                let herb = self.herbs.iter().find(|h| h.at == (x, y));
                let c = match (self.body_at((x, y)), herb) {
                    (Some(b), _) => char::from(b'0' + b as u8),
                    (None, Some(Herb { label: Some((d, _)), .. })) => {
                        if *d {
                            'd'
                        } else {
                            's'
                        }
                    }
                    (None, Some(h)) => {
                        if poisonous(self.law, h.kind) {
                            'x'
                        } else {
                            'o'
                        }
                    }
                    _ => '.',
                };
                out.push(c);
                out.push(' ');
            }
            out.push('\n');
        }
        out
    }
}
