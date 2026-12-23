//! Laws of a meadow, and a mind that keeps an exact belief over all of them.

use rand::Rng;
use rand_chacha::ChaCha8Rng;

pub const KINDS: usize = 27;
/// Rules that name two of the three attributes: 3 pairs of attributes, 9 value pairs each.
const RULES: usize = 27;

fn attribute(kind: usize, a: usize) -> usize {
    kind / 3usize.pow(a as u32) % 3
}

fn rule_covers(rule: usize, kind: usize) -> bool {
    let (x, y) = [(0, 1), (0, 2), (1, 2)][rule / 9];
    attribute(kind, x) == rule % 9 / 3 && attribute(kind, y) == rule % 3
}

/// Bit `k` is set when herb kind `k` is poisonous.
pub type Law = u32;

/// Every way to pick `rules` different rules (two or three).
pub fn all_laws(rules: usize) -> Vec<Law> {
    let mask = |r: usize| (0..KINDS).filter(|&k| rule_covers(r, k)).fold(0u32, |m, k| m | 1 << k);
    let mut laws = Vec::new();
    for a in 0..RULES {
        for b in a + 1..RULES {
            if rules == 2 {
                laws.push(mask(a) | mask(b));
            } else {
                laws.extend((b + 1..RULES).map(|c| mask(a) | mask(b) | mask(c)));
            }
        }
    }
    laws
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
    /// Chance of labelling a herb, or telling a neighbour about one, when sure of it.
    pub mark: f64,
    /// Chance that what it says is true.
    pub honesty: f64,
    /// Assumed reliability of what others say: 0.5 ignores them.
    pub trust: f64,
    /// Chance of pushing someone who is in the way.
    pub shove: f64,
    /// Chance of choosing what to say by what the listener is not yet known to know.
    pub aim: f64,
}

impl Traits {
    pub fn random(rng: &mut ChaCha8Rng) -> Self {
        let mut r = || rng.random::<f64>();
        Self { risk: r(), watch: r(), mark: r(), honesty: r(), trust: r(), shove: r(), aim: r() }
    }

    pub fn genes(&mut self) -> [&mut f64; 7] {
        [
            &mut self.risk,
            &mut self.watch,
            &mut self.mark,
            &mut self.honesty,
            &mut self.trust,
            &mut self.shove,
            &mut self.aim,
        ]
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
    pub fn new(traits: Traits, laws: &[Law]) -> Self {
        let mut m =
            Self { traits, possible: vec![true; laws.len()], hearsay: vec![1.0; laws.len()], poison: [0.0; KINDS] };
        m.refresh(laws);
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

    /// Kinds whose status this mind takes as settled, with that status.
    pub fn sure(&self) -> impl Iterator<Item = (usize, bool)> + '_ {
        let settled = |(k, &p): (usize, &f64)| (!(0.02..=0.98).contains(&p)).then_some((k, p > 0.5));
        self.poison.iter().enumerate().filter_map(settled)
    }

    /// Score over all kinds, 0 to 1. The first version (`proper == false`) averages the chance
    /// given to the truth, which rewards overconfidence. The Brier version does not: its best
    /// answer is always one's honest belief.
    pub fn exam(&self, law: Law, proper: bool) -> f64 {
        let score = |k: usize| {
            let miss = if poisonous(law, k) { 1.0 - self.poison[k] } else { self.poison[k] };
            1.0 - if proper { miss * miss } else { miss }
        };
        (0..KINDS).map(score).sum::<f64>() / KINDS as f64
    }
}
