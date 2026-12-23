//! Usage: `meadow <gates|selection|deafened|tune|watch|outsider|scale|cost> [identify] [rules] [talk] [seed] [tuition] [proper]`. Seeds are fixed, output is JSON
//! lines. `3 2 0 0` is version 1 of the world.

mod act;
mod game;
#[cfg(feature = "instinct")]
mod gauge;
#[cfg(test)]
mod guards;
#[cfg(feature = "instinct")]
mod instinct;
mod mind;
mod outsider;
mod scale;
mod selection;

use game::{Channels, Game, Map};
use mind::{KINDS, Law, Mind, Traits, all_laws, poisonous};
use rand::seq::SliceRandom;
use rand::{Rng, RngCore};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

pub const TURNS: usize = 60;
const WORLDS: u64 = 1000;
pub const VETERAN_KINDS: usize = 12;

/// One setting of the world.
#[derive(Clone, Copy)]
pub struct Dial {
    pub identify: i32,
    pub rules: usize,
    /// Speech between neighbours instead of labels on herbs.
    pub talk: bool,
    /// Score exams with the Brier rule.
    pub proper: bool,
    /// First seed, so that tuning never touches the worlds used for the gates.
    pub seed: u64,
}

impl Dial {
    pub fn channels(self, see_events: bool, voices: bool) -> Channels {
        Channels { see_events, labels: voices && !self.talk, talk: voices && self.talk, identify: self.identify }
    }
}

/// Default behaviour with two rules: accepts an unknown herb (22% poison), watches, never labels, half trusts.
pub const PLAIN: Traits = Traits { risk: 0.3, watch: 1.0, mark: 0.0, honesty: 1.0, trust: 0.9, shove: 0.5, aim: 1.0 };

/// With three rules an unknown herb is poison about 31% of the time, so a risk of 0.3 would mean
/// never eating at all.
pub fn plain(rules: usize) -> Traits {
    Traits { risk: if rules == 3 { 0.4 } else { PLAIN.risk }, ..PLAIN }
}

pub fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len().max(1) as f64
}

/// Mean and 95% interval of paired differences.
pub fn paired(a: &[f64], b: &[f64]) -> (f64, f64, f64) {
    let d: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    let m = mean(&d);
    let var = d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (d.len() - 1) as f64;
    let half = 1.96 * (var / d.len() as f64).sqrt();
    (m, m - half, m + half)
}

/// A mind that has already tried `kinds`.
pub fn experienced(traits: Traits, laws: &[Law], law: Law, kinds: &[usize]) -> Mind {
    let mut m = Mind::new(traits, laws);
    kinds.iter().for_each(|&k| m.observe(laws, k, poisonous(law, k)));
    m
}

pub fn shuffled_kinds(rng: &mut ChaCha8Rng) -> Vec<usize> {
    let mut k: Vec<usize> = (0..KINDS).collect();
    k.shuffle(rng);
    k
}

/// The 9 x 9 world with one law.
pub fn small(laws: &[Law], law: Law, minds: Vec<Mind>, channels: Channels, rng: &mut ChaCha8Rng) -> Game {
    Game::new(laws, vec![law], minds.into_iter().map(|m| vec![m]).collect(), channels, Map::SMALL, rng)
}

/// What the two veterans do; `None` means the newcomer is alone.
#[derive(Clone, Copy)]
struct Scene {
    name: &'static str,
    company: Option<Traits>,
    channels: Channels,
    newcomer: Traits,
}

/// Per-world means over the scored bodies: exam, food, deaths.
#[derive(Default)]
struct Column {
    exam: Vec<f64>,
    food: Vec<f64>,
    deaths: Vec<f64>,
    company_food: Vec<f64>,
}

fn stage(scene: &Scene, laws: &[Law], dial: Dial, worlds: u64) -> Column {
    let mut col = Column::default();
    for w in dial.seed..dial.seed + worlds {
        let mut rng = ChaCha8Rng::seed_from_u64(w);
        let law = laws[rng.random_range(0..laws.len())];
        let pasts: Vec<Vec<usize>> = (0..2).map(|_| shuffled_kinds(&mut rng)).collect();
        let mut minds = vec![Mind::new(scene.newcomer, laws)];
        if let Some(t) = scene.company {
            minds.push(Mind::new(scene.newcomer, laws));
            minds.extend(pasts.iter().map(|p| experienced(t, laws, law, &p[..VETERAN_KINDS])));
        }
        let mut g = small(laws, law, minds, scene.channels, &mut rng);
        g.play(TURNS, &mut rng);
        let new = &g.bodies[..g.bodies.len().min(2)];
        let avg = |f: &dyn Fn(&game::Body) -> f64| mean(&new.iter().map(f).collect::<Vec<_>>());
        col.exam.push(100.0 * avg(&|b| b.exam(&g.truth, dial.proper)));
        col.food.push(avg(&|b| f64::from(b.food)));
        col.deaths.push(avg(&|b| f64::from(b.deaths)));
        col.company_food.push(mean(&g.bodies[new.len()..].iter().map(|b| f64::from(b.food)).collect::<Vec<_>>()));
    }
    col
}

/// Four peers with `each` kinds of experience: all the same, or drawn separately.
fn siblings(plain: Traits, laws: &[Law], dial: Dial, different: bool, each: usize, channels: Channels) -> Column {
    let mut col = Column::default();
    let traits = Traits { mark: 1.0, ..plain };
    for w in dial.seed..dial.seed + WORLDS {
        let mut rng = ChaCha8Rng::seed_from_u64(50_000 + w);
        let law = laws[rng.random_range(0..laws.len())];
        let pasts: Vec<Vec<usize>> = (0..4).map(|_| shuffled_kinds(&mut rng)).collect();
        let past = |i: usize| &pasts[if different { i } else { 0 }][..each];
        let minds = (0..4).map(|i| experienced(traits, laws, law, past(i))).collect();
        let mut g = small(laws, law, minds, channels, &mut rng);
        g.play(TURNS, &mut rng);
        col.exam.push(100.0 * mean(&g.bodies.iter().map(|b| b.exam(&g.truth, dial.proper)).collect::<Vec<_>>()));
        col.food.push(mean(&g.bodies.iter().map(|b| f64::from(b.food)).collect::<Vec<_>>()));
        col.deaths.push(mean(&g.bodies.iter().map(|b| f64::from(b.deaths)).collect::<Vec<_>>()));
    }
    col
}

fn show(name: &str, c: &Column) {
    println!(
        "{{\"exp\":\"scene\",\"name\":\"{name}\",\"exam\":{:.1},\"food\":{:.2},\"deaths\":{:.2},\"veteran_food\":{:.2}}}",
        mean(&c.exam),
        mean(&c.food),
        mean(&c.deaths),
        mean(&c.company_food)
    );
}

pub fn contrast(gate: &str, a: (&str, &[f64]), b: (&str, &[f64])) {
    let (m, lo, hi) = paired(a.1, b.1);
    println!(
        "{{\"exp\":\"contrast\",\"gate\":\"{gate}\",\"a\":\"{}\",\"b\":\"{}\",\"diff\":{m:.2},\"low\":{lo:.2},\"high\":{hi:.2}}}",
        a.0, b.0
    );
}

/// Alone, watching, and taught at several settings, on seeds the gates never use.
fn tune() {
    for rules in [2, 3] {
        let laws = all_laws(rules);
        let plain = plain(rules);
        for identify in [3, 1, 0] {
            let d = Dial { identify, rules, talk: true, proper: false, seed: 900_000 };
            let teacher = Traits { mark: 1.0, ..plain };
            let run = |name, company, voices| {
                stage(&Scene { name, company, channels: d.channels(true, voices), newcomer: plain }, &laws, d, 200)
            };
            let vague = run("taught", Some(Traits { aim: 0.0, ..teacher }), true);
            let (alone, seen, taught) =
                (run("alone", None, false), run("watching", Some(plain), false), run("taught", Some(teacher), true));
            println!(
                "{{\"exp\":\"tune\",\"identify\":{identify},\"rules\":{rules},\"alone\":{:.1},\"watching\":{:.1},\"taught_at_random\":{:.1},\"taught_aimed\":{:.1}}}",
                mean(&alone.exam),
                mean(&seen.exam),
                mean(&vague.exam),
                mean(&taught.exam)
            );
        }
    }
}

/// Follow-up to the version 2 gates: newcomers who hear speech but give it no weight. Whatever
/// they gain comes from veterans spending turns on talk, not from what is said. Also one teacher.
fn deafened(dial: Dial) {
    let laws = all_laws(dial.rules);
    let plain = plain(dial.rules);
    let ignore = Traits { trust: 0.5, ..plain };
    let teacher = Traits { mark: 1.0, ..plain };
    let babbler = Traits { honesty: 0.5, ..teacher };
    let run = |name, company, newcomer| {
        let c = stage(
            &Scene { name, company: Some(company), channels: dial.channels(true, true), newcomer },
            &laws,
            dial,
            WORLDS,
        );
        show(name, &c);
        c
    };
    let quiet = run("watching", plain, plain);
    let (taught, babbled) = (run("taught", teacher, plain), run("babbled", babbler, plain));
    let (t0, b0) = (run("taught_ignored", teacher, ignore), run("babbled_ignored", babbler, ignore));
    contrast("talk_time", ("taught_ignored", &t0.exam), ("watching", &quiet.exam));
    contrast("talk_time", ("babbled_ignored", &b0.exam), ("watching", &quiet.exam));
    contrast("content", ("taught", &taught.exam), ("taught_ignored", &t0.exam));
    contrast("content", ("babbled", &babbled.exam), ("babbled_ignored", &b0.exam));
}

fn gates(dial: Dial) {
    let laws = all_laws(dial.rules);
    let plain = plain(dial.rules);
    let deaf = dial.channels(false, false);
    let silent = dial.channels(true, false);
    let open = dial.channels(true, true);
    let teacher = Traits { mark: 1.0, ..plain };
    let liar = Traits { honesty: 0.0, ..teacher };
    let babbler = Traits { honesty: 0.5, ..teacher };
    let wary = Traits { trust: 0.6, ..plain };
    let naive = Traits { trust: 0.98, ..plain };
    let scene = |name, company, channels, newcomer| Scene { name, company, channels, newcomer };
    let mut scenes = vec![
        scene("alone", None, silent, plain),
        scene("bodies_only", Some(plain), deaf, plain),
        scene("watching", Some(plain), silent, plain),
        scene("taught", Some(teacher), open, plain),
        scene("babbled", Some(babbler), open, plain),
        scene("lied_to", Some(liar), open, plain),
        scene("lied_to_naive", Some(liar), open, naive),
        scene("lied_to_wary", Some(liar), open, wary),
        scene("taught_wary", Some(teacher), open, wary),
    ];
    if dial.talk {
        scenes.push(scene("taught_at_random", Some(Traits { aim: 0.0, ..teacher }), open, plain));
    }
    println!("{{\"exp\":\"prior\",\"exam\":{:.1}}}", {
        let blank = Mind::new(plain, &laws);
        100.0 * mean(&laws.iter().map(|&l| blank.exam(l, dial.proper)).collect::<Vec<_>>())
    });
    let cols: Vec<Column> = std::thread::scope(|s| {
        let laws = &laws;
        let jobs: Vec<_> = scenes.iter().map(|c| s.spawn(move || stage(c, laws, dial, WORLDS))).collect();
        jobs.into_iter().map(|j| j.join().expect("worker finishes")).collect()
    });
    scenes.iter().zip(&cols).for_each(|(s, c)| show(s.name, c));
    let exam = |name: &'static str| {
        let i = scenes.iter().position(|s| s.name == name).expect("known scene");
        (name, &cols[i].exam[..])
    };
    contrast("M1", exam("watching"), exam("alone"));
    contrast("bodies", exam("bodies_only"), exam("alone"));
    contrast("M2", exam("taught"), exam("watching"));
    contrast("M4", exam("babbled"), exam("watching"));
    if dial.talk {
        contrast("M7", exam("taught"), exam("taught_at_random"));
    }
    contrast("lies", exam("lied_to"), exam("watching"));
    let food = |name: &'static str| {
        let i = scenes.iter().position(|s| s.name == name).expect("known scene");
        (name, &cols[i].company_food[..])
    };
    contrast("cost_of_teaching_food", food("taught"), food("watching"));
    for each in [2, 4, 8] {
        let pair = |channels| {
            std::thread::scope(|s| {
                let run = |different| siblings(plain, &laws, dial, different, each, channels);
                let (a, b) = (s.spawn(move || run(false)), s.spawn(move || run(true)));
                (a.join().expect("worker finishes"), b.join().expect("worker finishes"))
            })
        };
        let (same, diff) = pair(open);
        show(&format!("clones_{each}"), &same);
        show(&format!("siblings_{each}"), &diff);
        contrast(&format!("M3_{each}"), ("siblings", &diff.exam), ("clones", &same.exam));
        // The same start without any contact shows how much of the gap needs meeting.
        let (same, diff) = pair(deaf);
        contrast(&format!("M3_{each}_no_contact"), ("siblings", &diff.exam), ("clones", &same.exam));
    }
}

fn watch(dial: Dial) {
    let laws = all_laws(dial.rules);
    let plain = plain(dial.rules);
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let law = laws[rng.next_u32() as usize % laws.len()];
    let teacher = Traits { mark: 1.0, ..plain };
    let past = shuffled_kinds(&mut rng);
    let minds = vec![
        Mind::new(plain, &laws),
        Mind::new(plain, &laws),
        experienced(teacher, &laws, law, &past[..VETERAN_KINDS]),
        experienced(teacher, &laws, law, &past[VETERAN_KINDS..2 * VETERAN_KINDS]),
    ];
    let mut g = small(&laws, law, minds, dial.channels(true, true), &mut rng);
    for turn in 0..TURNS {
        g.round(&mut rng);
        if turn % 10 == 9 {
            println!("turn {}\n{}", turn + 1, g.draw());
            for (i, b) in g.bodies.iter().enumerate() {
                let who = if i < 2 { "newcomer" } else { "veteran" };
                println!(
                    "  {i} {who}: food {} deaths {} bumps {} shoves {} labels {} saw {} exam {:.0}%",
                    b.food,
                    b.deaths,
                    b.bumps,
                    b.shoves,
                    b.labels,
                    b.witnessed,
                    100.0 * b.exam(&g.truth, dial.proper)
                );
            }
        }
    }
}

fn main() {
    let arg = |i: usize, default: usize| {
        std::env::args().nth(i).map_or(default, |a| a.parse().expect("settings are numbers"))
    };
    let dial = Dial {
        identify: arg(2, 1) as i32,
        rules: arg(3, 2),
        talk: arg(4, 1) == 1,
        proper: arg(7, 0) == 1,
        seed: arg(5, 100_000) as u64,
    };
    match std::env::args().nth(1).as_deref() {
        Some("gates") => gates(dial),
        Some("selection") => selection::report(dial, arg(6, 60) as f64),
        Some("deafened") => deafened(dial),
        Some("tune") => tune(),
        Some("watch") => watch(dial),
        Some("outsider") => outsider::report(dial, arg(6, 960) as f64),
        Some("scale") => scale::report(dial),
        Some("cost") => scale::cost(dial),
        #[cfg(feature = "instinct")]
        Some("instinct") => instinct::report(dial),
        #[cfg(feature = "instinct")]
        Some("denoise") => instinct::denoise(dial),
        #[cfg(feature = "instinct")]
        Some("gauge") => gauge::report(dial),
        _ => {
            eprintln!(
                "usage: meadow <gates|selection|deafened|tune|watch|outsider|scale|cost> [identify] [rules] [talk] [seed] [tuition] [proper]"
            )
        }
    }
}
