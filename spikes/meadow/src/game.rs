//! The shared world: bodies, herbs, labels, and what each body can see. Senses are local and
//! lookups go through tile grids, so a turn costs the same on any map size.

use crate::mind::{KINDS, Law, Mind, poisonous};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, BTreeSet};

pub const SIGHT: i32 = 3;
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

/// Size of a map. Each of the `cut` x `cut` regions has its own hidden law.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    pub side: i32,
    pub cut: i32,
    pub herbs: usize,
}

impl Map {
    /// The 9 x 9 map of versions 1 and 2.
    pub const SMALL: Self = Self { side: 9, cut: 1, herbs: 14 };

    /// Same density of herbs as the small map.
    pub fn scaled(side: i32, cut: i32) -> Self {
        Self { side, cut, herbs: per_area(side, 14) }
    }

    /// Same density of bodies as the small map.
    pub fn bodies(self) -> usize {
        per_area(self.side, 4)
    }

    pub fn regions(self) -> usize {
        (self.cut * self.cut) as usize
    }

    pub fn region(self, t: Tile) -> usize {
        (t.0 * self.cut / self.side + self.cut * (t.1 * self.cut / self.side)) as usize
    }

    pub fn inside(self, t: Tile) -> bool {
        (0..self.side).contains(&t.0) && (0..self.side).contains(&t.1)
    }

    fn slot(self, t: Tile) -> usize {
        (t.1 * self.side + t.0) as usize
    }
}

fn per_area(side: i32, on_small: i32) -> usize {
    ((side * side * on_small + 40) / 81) as usize
}

#[derive(Clone, Copy)]
pub struct Herb {
    pub at: Tile,
    pub kind: usize,
    age: u32,
    pub id: usize,
    /// `Some((danger, author))` once labelled.
    pub label: Option<(bool, usize)>,
}

pub struct Body {
    /// One mind per region.
    pub minds: Vec<Mind>,
    pub at: Tile,
    /// Turns until it returns, 0 when alive.
    pub absent: u32,
    pub food: u32,
    pub deaths: u32,
    pub bumps: u32,
    pub shoves: u32,
    pub labels: u32,
    pub witnessed: u32,
    read: BTreeSet<usize>,
    /// Herbs whose kind this body has made out.
    pub known: BTreeSet<usize>,
    /// By other body and region: the laws it could still believe given what this one told it or
    /// saw it live through. Absent until they have had anything to do with each other.
    pub models: BTreeMap<(usize, usize), Vec<bool>>,
}

impl Body {
    /// Mean exam over all regions, 0 to 1.
    pub fn exam(&self, truth: &[Law], proper: bool) -> f64 {
        self.minds.iter().zip(truth).map(|(m, &l)| m.exam(l, proper)).sum::<f64>() / truth.len() as f64
    }
}

pub struct Game {
    pub laws: Vec<Law>,
    /// The hidden law of each region.
    pub truth: Vec<Law>,
    pub bodies: Vec<Body>,
    pub herbs: Vec<Herb>,
    pub channels: Channels,
    pub map: Map,
    herb_on: Vec<Option<usize>>,
    body_on: Vec<Option<usize>>,
    next_id: usize,
    turn: usize,
}

pub fn within(a: Tile, b: Tile, d: i32) -> bool {
    (a.0 - b.0).abs() <= d && (a.1 - b.1).abs() <= d
}

impl Game {
    /// `minds[i]` holds one mind per region for body `i`.
    pub fn new(
        laws: &[Law],
        truth: Vec<Law>,
        minds: Vec<Vec<Mind>>,
        channels: Channels,
        map: Map,
        rng: &mut ChaCha8Rng,
    ) -> Self {
        assert!(truth.len() == map.regions() && minds.iter().all(|m| m.len() == map.regions()));
        assert!(minds.len() + map.herbs < (map.side * map.side) as usize, "map too full to place everything");
        let tiles = (map.side * map.side) as usize;
        let mut g = Self {
            laws: laws.to_vec(),
            truth,
            bodies: Vec::new(),
            herbs: Vec::new(),
            channels,
            map,
            herb_on: vec![None; tiles],
            body_on: vec![None; tiles],
            next_id: 0,
            turn: 0,
        };
        for minds in minds {
            let at = g.free_tile(rng);
            g.body_on[map.slot(at)] = Some(g.bodies.len());
            g.bodies.push(Body {
                minds,
                at,
                absent: 0,
                food: 0,
                deaths: 0,
                bumps: 0,
                shoves: 0,
                labels: 0,
                witnessed: 0,
                read: BTreeSet::new(),
                known: BTreeSet::new(),
                models: BTreeMap::new(),
            });
        }
        for _ in 0..map.herbs {
            g.grow(rng);
        }
        g
    }

    pub fn body_at(&self, t: Tile) -> Option<usize> {
        self.map.inside(t).then(|| self.body_on[self.map.slot(t)]).flatten()
    }

    pub fn herb_at(&self, t: Tile) -> Option<usize> {
        self.map.inside(t).then(|| self.herb_on[self.map.slot(t)]).flatten()
    }

    /// Tiles of the map within `d` of `t`.
    fn around(&self, t: Tile, d: i32) -> impl Iterator<Item = Tile> + use<> {
        let last = self.map.side - 1;
        let (xs, ys) = ((t.0 - d).max(0)..=(t.0 + d).min(last), (t.1 - d).max(0)..=(t.1 + d).min(last));
        ys.flat_map(move |y| xs.clone().map(move |x| (x, y)))
    }

    /// Indices of nearby herbs, ascending.
    pub fn herbs_near(&self, t: Tile, d: i32) -> Vec<usize> {
        let mut v: Vec<usize> = self.around(t, d).filter_map(|t| self.herb_at(t)).collect();
        v.sort_unstable();
        v
    }

    /// Indices of nearby living bodies, ascending.
    pub fn bodies_near(&self, t: Tile, d: i32) -> Vec<usize> {
        let mut v: Vec<usize> = self.around(t, d).filter_map(|t| self.body_at(t)).collect();
        v.sort_unstable();
        v
    }

    fn free_tile(&self, rng: &mut ChaCha8Rng) -> Tile {
        loop {
            let t = (rng.random_range(0..self.map.side), rng.random_range(0..self.map.side));
            if self.body_at(t).is_none() && self.herb_at(t).is_none() {
                return t;
            }
        }
    }

    fn grow(&mut self, rng: &mut ChaCha8Rng) {
        let at = self.free_tile(rng);
        self.next_id += 1;
        // Staggered ages keep the whole meadow from renewing at once.
        let age = rng.random_range(0..HERB_LIFE / 2);
        self.herb_on[self.map.slot(at)] = Some(self.herbs.len());
        self.herbs.push(Herb { at, kind: rng.random_range(0..KINDS), age, id: self.next_id, label: None });
    }

    pub fn play(&mut self, turns: usize, rng: &mut ChaCha8Rng) {
        for _ in 0..turns {
            self.round(rng);
        }
    }

    /// Every body acts once by the hand-made rules. The first to act rotates.
    pub fn round(&mut self, rng: &mut ChaCha8Rng) {
        self.round_by(rng, &mut |g, who, rng| g.choose(who, rng));
    }

    /// Every body acts once, with `pilot` deciding what it does.
    pub fn round_by(
        &mut self,
        rng: &mut ChaCha8Rng,
        pilot: &mut dyn FnMut(&Self, usize, &mut ChaCha8Rng) -> crate::act::Act,
    ) {
        let n = self.bodies.len();
        for i in 0..n {
            let who = (self.turn + i) % n;
            if self.bodies[who].absent > 0 {
                self.bodies[who].absent -= 1;
                if self.bodies[who].absent == 0 {
                    let at = self.free_tile(rng);
                    self.bodies[who].at = at;
                    self.body_on[self.map.slot(at)] = Some(who);
                }
                continue;
            }
            self.look(who);
            if self.channels.labels {
                self.read_labels(who);
            }
            let act = pilot(self, who, rng);
            self.perform(who, act, rng);
        }
        self.turn += 1;
        self.herbs.iter_mut().for_each(|h| h.age += 1);
        let before = self.herbs.len();
        self.herbs.retain(|h| h.age < HERB_LIFE);
        if self.herbs.len() < before {
            self.herb_on.fill(None);
            for (i, h) in self.herbs.iter().enumerate() {
                self.herb_on[self.map.slot(h.at)] = Some(i);
            }
        }
        for _ in self.herbs.len()..before {
            self.grow(rng);
        }
    }

    fn look(&mut self, who: usize) {
        for i in self.herbs_near(self.bodies[who].at, self.channels.identify) {
            self.bodies[who].known.insert(self.herbs[i].id);
        }
    }

    fn read_labels(&mut self, who: usize) {
        for i in self.herbs_near(self.bodies[who].at, SIGHT) {
            let (h, region) = (self.herbs[i], self.map.region(self.herbs[i].at));
            let body = &mut self.bodies[who];
            if let Some((danger, author)) = h.label
                && author != who
                && body.known.contains(&h.id)
                && body.read.insert(h.id)
            {
                body.minds[region].hear(&self.laws, h.kind, danger);
            }
        }
    }

    /// `who` now takes it that `other` knows whether `kind` is poisonous in `region`.
    pub fn assume(&mut self, who: usize, other: usize, region: usize, kind: usize, danger: bool) {
        let n = self.laws.len();
        let model = self.bodies[who].models.entry((other, region)).or_insert_with(|| vec![true; n]);
        for (m, &law) in model.iter_mut().zip(&self.laws) {
            *m &= poisonous(law, kind) == danger;
        }
    }

    pub fn go(&mut self, who: usize, (dx, dy): Tile, rng: &mut ChaCha8Rng) {
        let at = self.bodies[who].at;
        let to = (at.0 + dx, at.1 + dy);
        if !self.map.inside(to) {
            return;
        }
        if let Some(other) = self.body_at(to) {
            self.bodies[who].bumps += 1;
            let behind = (to.0 + dx, to.1 + dy);
            let room = self.map.inside(behind) && self.body_at(behind).is_none();
            if !room || !rng.random_bool(self.bodies[who].minds[0].traits.shove) {
                return;
            }
            self.place(other, behind);
            self.bodies[who].shoves += 1;
        }
        self.place(who, to);
    }

    fn place(&mut self, who: usize, to: Tile) {
        let from = self.map.slot(self.bodies[who].at);
        if self.body_on[from] == Some(who) {
            self.body_on[from] = None;
        }
        self.bodies[who].at = to;
        self.body_on[self.map.slot(to)] = Some(who);
    }

    pub fn eat(&mut self, who: usize, herb: usize, rng: &mut ChaCha8Rng) {
        let Herb { at, kind, id, .. } = self.herbs.swap_remove(herb);
        self.herb_on[self.map.slot(at)] = None;
        if let Some(moved) = self.herbs.get(herb) {
            self.herb_on[self.map.slot(moved.at)] = Some(herb);
        }
        let region = self.map.region(at);
        let died = poisonous(self.truth[region], kind);
        self.bodies[who].minds[region].observe(&self.laws, kind, died);
        if self.channels.see_events {
            for i in self.bodies_near(at, SIGHT) {
                let b = &mut self.bodies[i];
                if i != who
                    && (within(b.at, at, self.channels.identify) || b.known.contains(&id))
                    && rng.random_bool(b.minds[0].traits.watch)
                {
                    b.witnessed += 1;
                    b.minds[region].observe(&self.laws, kind, died);
                    self.assume(i, who, region, kind, died);
                }
            }
        }
        let b = &mut self.bodies[who];
        if died {
            b.deaths += 1;
            b.absent = DEATH_TURNS;
            self.body_on[self.map.slot(b.at)] = None;
        } else {
            b.food += 1;
        }
        self.grow(rng);
    }

    /// Bodies are digits (then `#`), herbs `o` (good) or `x` (poison), labels `s` or `d`.
    pub fn draw(&self) -> String {
        let mut out = String::new();
        for y in 0..self.map.side {
            for x in 0..self.map.side {
                let herb = self.herb_at((x, y)).map(|i| self.herbs[i]);
                out.push(match (self.body_at((x, y)), herb) {
                    (Some(b), _) => char::from_digit(b as u32, 10).unwrap_or('#'),
                    (None, Some(Herb { label: Some((d, _)), .. })) => ['s', 'd'][usize::from(d)],
                    (None, Some(h)) => ['o', 'x'][usize::from(poisonous(self.truth[self.map.region((x, y))], h.kind))],
                    _ => '.',
                });
                out.push(' ');
            }
            out.push('\n');
        }
        out
    }
}
