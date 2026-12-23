//! Usage: `meadow <gates|selection|watch>`. Seeds are fixed, output is JSON lines.

mod game;
mod mind;
mod selection;

use game::{Channels, Game};
use mind::{KINDS, Law, Mind, Traits, all_laws, poisonous};
use rand::seq::SliceRandom;
use rand::{Rng, RngCore};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

pub const TURNS: usize = 60;
const WORLDS: u64 = 1000;
pub const VETERAN_KINDS: usize = 12;

pub const OPEN: Channels = Channels { see_events: true, labels: true };

/// Sensible default behaviour: accepts an unknown herb, watches, never labels, half trusts.
const PLAIN: Traits = Traits { risk: 0.3, watch: 1.0, mark: 0.0, honesty: 1.0, trust: 0.9, shove: 0.5 };

pub fn mean(xs: &[f64]) -> f64 {
    xs.iter().sum::<f64>() / xs.len().max(1) as f64
}

/// Mean and 95% interval of paired differences.
fn paired(a: &[f64], b: &[f64]) -> (f64, f64, f64) {
    let d: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    let m = mean(&d);
    let var = d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (d.len() - 1) as f64;
    let half = 1.96 * (var / d.len() as f64).sqrt();
    (m, m - half, m + half)
}

/// A mind that has already tried `kinds`.
pub fn experienced(traits: Traits, laws: &[Law], law: Law, kinds: &[usize]) -> Mind {
    let mut m = Mind::new(traits);
    kinds.iter().for_each(|&k| m.observe(laws, k, poisonous(law, k)));
    m
}

pub fn shuffled_kinds(rng: &mut ChaCha8Rng) -> Vec<usize> {
    let mut k: Vec<usize> = (0..KINDS).collect();
    k.shuffle(rng);
    k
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

fn stage(scene: &Scene, laws: &[Law]) -> Column {
    let mut col = Column::default();
    for w in 0..WORLDS {
        let mut rng = ChaCha8Rng::seed_from_u64(w);
        let law = laws[rng.random_range(0..laws.len())];
        let pasts: Vec<Vec<usize>> = (0..2).map(|_| shuffled_kinds(&mut rng)).collect();
        let mut minds = vec![Mind::new(scene.newcomer)];
        if let Some(t) = scene.company {
            minds.push(Mind::new(scene.newcomer));
            minds.extend(pasts.iter().map(|p| experienced(t, laws, law, &p[..VETERAN_KINDS])));
        }
        let mut g = Game::new(laws, law, minds, scene.channels, &mut rng);
        g.play(TURNS, &mut rng);
        let new = &g.bodies[..g.bodies.len().min(2)];
        let avg = |f: &dyn Fn(&game::Body) -> f64| mean(&new.iter().map(f).collect::<Vec<_>>());
        col.exam.push(100.0 * avg(&|b| b.mind.exam(law)));
        col.food.push(avg(&|b| f64::from(b.food)));
        col.deaths.push(avg(&|b| f64::from(b.deaths)));
        col.company_food.push(mean(&g.bodies[new.len()..].iter().map(|b| f64::from(b.food)).collect::<Vec<_>>()));
    }
    col
}

/// Four peers with `each` kinds of experience: all the same, or drawn separately.
fn siblings(laws: &[Law], different: bool, each: usize, channels: Channels) -> Column {
    let mut col = Column::default();
    let traits = Traits { mark: 1.0, ..PLAIN };
    for w in 0..WORLDS {
        let mut rng = ChaCha8Rng::seed_from_u64(50_000 + w);
        let law = laws[rng.random_range(0..laws.len())];
        let pasts: Vec<Vec<usize>> = (0..4).map(|_| shuffled_kinds(&mut rng)).collect();
        let past = |i: usize| &pasts[if different { i } else { 0 }][..each];
        let minds = (0..4).map(|i| experienced(traits, laws, law, past(i))).collect();
        let mut g = Game::new(laws, law, minds, channels, &mut rng);
        g.play(TURNS, &mut rng);
        col.exam.push(100.0 * mean(&g.bodies.iter().map(|b| b.mind.exam(law)).collect::<Vec<_>>()));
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

fn contrast(gate: &str, a: (&str, &[f64]), b: (&str, &[f64])) {
    let (m, lo, hi) = paired(a.1, b.1);
    println!(
        "{{\"exp\":\"contrast\",\"gate\":\"{gate}\",\"a\":\"{}\",\"b\":\"{}\",\"diff\":{m:.2},\"low\":{lo:.2},\"high\":{hi:.2}}}",
        a.0, b.0
    );
}

fn gates() {
    let laws = all_laws();
    let deaf = Channels { see_events: false, labels: false };
    let silent = Channels { see_events: true, labels: false };
    let teacher = Traits { mark: 1.0, ..PLAIN };
    let liar = Traits { honesty: 0.0, ..teacher };
    let babbler = Traits { honesty: 0.5, ..teacher };
    let wary = Traits { trust: 0.6, ..PLAIN };
    let naive = Traits { trust: 0.98, ..PLAIN };
    let scene = |name, company, channels, newcomer| Scene { name, company, channels, newcomer };
    let scenes = [
        scene("alone", None, silent, PLAIN),
        scene("bodies_only", Some(PLAIN), deaf, PLAIN),
        scene("watching", Some(PLAIN), silent, PLAIN),
        scene("taught", Some(teacher), OPEN, PLAIN),
        scene("babbled", Some(babbler), OPEN, PLAIN),
        scene("lied_to", Some(liar), OPEN, PLAIN),
        scene("lied_to_naive", Some(liar), OPEN, naive),
        scene("lied_to_wary", Some(liar), OPEN, wary),
        scene("taught_wary", Some(teacher), OPEN, wary),
    ];
    println!("{{\"exp\":\"prior\",\"exam\":{:.1}}}", {
        let blank = Mind::new(PLAIN);
        100.0 * mean(&laws.iter().map(|&l| blank.exam(l)).collect::<Vec<_>>())
    });
    let cols: Vec<Column> = scenes.iter().map(|s| stage(s, &laws)).collect();
    scenes.iter().zip(&cols).for_each(|(s, c)| show(s.name, c));
    let exam = |name: &'static str| {
        let i = scenes.iter().position(|s| s.name == name).expect("known scene");
        (name, &cols[i].exam[..])
    };
    contrast("M1", exam("watching"), exam("alone"));
    contrast("bodies", exam("bodies_only"), exam("alone"));
    contrast("M2", exam("taught"), exam("watching"));
    contrast("M4", exam("babbled"), exam("watching"));
    contrast("lies", exam("lied_to"), exam("watching"));
    let food = |name: &'static str| {
        let i = scenes.iter().position(|s| s.name == name).expect("known scene");
        (name, &cols[i].company_food[..])
    };
    contrast("cost_of_teaching_food", food("taught"), food("watching"));
    for each in [2, 4, 8] {
        let (same, diff) = (siblings(&laws, false, each, OPEN), siblings(&laws, true, each, OPEN));
        show(&format!("clones_{each}"), &same);
        show(&format!("siblings_{each}"), &diff);
        contrast(&format!("M3_{each}"), ("siblings", &diff.exam), ("clones", &same.exam));
        // The same start without any contact shows how much of the gap needs meeting.
        let (same, diff) = (siblings(&laws, false, each, deaf), siblings(&laws, true, each, deaf));
        contrast(&format!("M3_{each}_no_contact"), ("siblings", &diff.exam), ("clones", &same.exam));
    }
}

fn watch() {
    let laws = all_laws();
    let mut rng = ChaCha8Rng::seed_from_u64(7);
    let law = laws[rng.next_u32() as usize % laws.len()];
    let teacher = Traits { mark: 1.0, ..PLAIN };
    let past = shuffled_kinds(&mut rng);
    let minds = vec![
        Mind::new(PLAIN),
        Mind::new(PLAIN),
        experienced(teacher, &laws, law, &past[..VETERAN_KINDS]),
        experienced(teacher, &laws, law, &past[VETERAN_KINDS..2 * VETERAN_KINDS]),
    ];
    let mut g = Game::new(&laws, law, minds, OPEN, &mut rng);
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
                    100.0 * b.mind.exam(law)
                );
            }
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("gates") => gates(),
        Some("selection") => selection::report(),
        Some("watch") => watch(),
        _ => eprintln!("usage: meadow <gates|selection|watch>"),
    }
}
