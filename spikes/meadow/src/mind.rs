//! Laws of a meadow, and a mind that keeps an exact belief over all of them.

use rand::Rng;
use rand_chacha::ChaCha8Rng;

pub const KINDS: usize = 27;
/// Rules that name two of the three attributes: 3 pairs of attributes, 9 value pairs each.
const RULES: usize = 27;
const LAWS: usize = RULES * (RULES - 1) / 2;

fn attribute(kind: usize, a: usize) -> usize {
    kind / 3usize.pow(a as u32) % 3
}

fn rule_covers(rule: usize, kind: usize) -> bool {
    let (x, y) = [(0, 1), (0, 2), (1, 2)][rule / 9];
    attribute(kind, x) == rule % 9 / 3 && attribute(kind, y) == rule % 3
}

/// Bit `k` is set when herb kind `k` is poisonous.
pub type Law = u32;

pub fn all_laws() -> Vec<Law> {
    let mask = |r: usize| (0..KINDS).filter(|&k| rule_covers(r, k)).fold(0u32, |m, k| m | 1 << k);
    (0..RULES).flat_map(|a| (a + 1..RULES).map(move |b| mask(a) | mask(b))).collect()
}

pub fn poisonous(law: Law, kind: usize) -> bool {
    law >> kind & 1 == 1
}

/// Inherited behaviour. Every value lies in `0..=1`.
#[derive(Clone, Copy, Debug)]
pub struct Traits {
    /// Highest chance of poison it will accept.
    pub risk: f64,
    /// Chance of learning from an event it sees.
    pub watch: f64,
    /// Chance of labelling a herb it is sure about.
    pub mark: f64,
    /// Chance that a label is true.
    pub honesty: f64,
    /// Assumed reliability of labels: 0.5 ignores them.
    pub trust: f64,
    /// Chance of pushing someone who is in the way.
    pub shove: f64,
}

impl Traits {
    pub fn random(rng: &mut ChaCha8Rng) -> Self {
        let mut r = || rng.random::<f64>();
        Self { risk: r(), watch: r(), mark: r(), honesty: r(), trust: r(), shove: r() }
    }

    pub fn genes(&mut self) -> [&mut f64; 6] {
        [&mut self.risk, &mut self.watch, &mut self.mark, &mut self.honesty, &mut self.trust, &mut self.shove]
    }
}

#[derive(Clone)]
pub struct Mind {
    pub traits: Traits,
    /// Laws not yet contradicted by anything eaten or witnessed.
    possible: Vec<bool>,
    /// Odds multiplier from labels alone.
    hearsay: Vec<f64>,
    /// Chance that each kind is poisonous.
    pub poison: [f64; KINDS],
}

impl Mind {
    pub fn new(traits: Traits) -> Self {
        let mut m = Self { traits, possible: vec![true; LAWS], hearsay: vec![1.0; LAWS], poison: [0.0; KINDS] };
        m.refresh(&all_laws());
        m
    }

    fn refresh(&mut self, laws: &[Law]) {
        let mut total = 0.0;
        let mut poison = [0.0; KINDS];
        for (i, &law) in laws.iter().enumerate() {
            if self.possible[i] {
                total += self.hearsay[i];
                for (k, p) in poison.iter_mut().enumerate() {
                    if poisonous(law, k) {
                        *p += self.hearsay[i];
                    }
                }
            }
        }
        self.poison = poison.map(|p| p / total);
    }

    /// First-hand or witnessed: certain, so contradicted laws are gone for good.
    pub fn observe(&mut self, laws: &[Law], kind: usize, died: bool) {
        for (i, &law) in laws.iter().enumerate() {
            self.possible[i] &= poisonous(law, kind) == died;
        }
        self.refresh(laws);
    }

    /// Told by a label: shifts the odds and can always be overturned by observation.
    pub fn hear(&mut self, laws: &[Law], kind: usize, danger: bool) {
        let r = self.traits.trust.clamp(0.02, 0.98);
        for (i, &law) in laws.iter().enumerate() {
            self.hearsay[i] *= if poisonous(law, kind) == danger { r } else { 1.0 - r };
        }
        let top = self.hearsay.iter().copied().fold(0.0, f64::max);
        self.hearsay.iter_mut().for_each(|h| *h = (*h / top).max(1e-9));
        self.refresh(laws);
    }

    /// Average probability given to the truth over all kinds.
    pub fn exam(&self, law: Law) -> f64 {
        let score = |k: usize| if poisonous(law, k) { self.poison[k] } else { 1.0 - self.poison[k] };
        (0..KINDS).map(score).sum::<f64>() / KINDS as f64
    }
}
