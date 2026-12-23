//! The denoiser head as a gauge of understanding: it reads the noise the model expects in its own
//! prediction. Is the reading true, does it fall with learning, and is it worth following?

use crate::act::{Act, MOVES};
use crate::game::Map;
use crate::instinct::{EAT, EPOCHS, Lessons, Oddity, TURNS, VIEW, act_for, draw, lessons_of, train, view};
use crate::mind::{Law, all_laws};
use crate::scale::{Company, Trial, seat};
use crate::{Dial, contrast, mean, plain};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_jepa::DOMAIN_CRAFTER;
use smcts_jepa::neural_runtime::NeuralBurnRuntime;
use std::collections::BTreeMap;

const TRAIN_SEED: u64 = 1_610_000;
const EVAL_SEED: u64 = 1_710_000;
const WORLDS: u64 = 200;
/// How strongly a curious or cautious player follows the gauge.
const PULL: f32 = 2.0;

/// One step: what the gauge read, how wrong the prediction was, and which lesson it was.
struct Reading {
    noise: f64,
    error: f64,
    sample: usize,
}

/// Exam, food, and deaths by world.
type Player = [Vec<f64>; 3];
/// Two columns to compare, game by game.
type Pair = (Vec<f64>, Vec<f64>);

fn read(net: &NeuralBurnRuntime, l: &Lessons) -> Vec<Reading> {
    let encode = |x: &[f32]| net.encode_single_slice(x, DOMAIN_CRAFTER).expect("view fits the model");
    let mut out = Vec::new();
    for (c, chunk) in l.samples.chunks(256).enumerate() {
        let z: Vec<_> = chunk.iter().map(|s| encode(&s.obs)).collect();
        let acts: Vec<usize> = chunk.iter().map(|s| s.action).collect();
        let steps = net.predict_batch_domain(&z, &acts, DOMAIN_CRAFTER).expect("prediction runs");
        for (i, (s, p)) in chunk.iter().zip(steps).enumerate() {
            let seen = encode(&s.next_obs);
            let error = p.z_next.iter().zip(seen).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt();
            out.push(Reading { noise: f64::from(p.denoiser_penalty), error: f64::from(error), sample: c * 256 + i });
        }
    }
    out
}

/// Mean error of always predicting the average outcome.
fn constant_guess(net: &NeuralBurnRuntime, l: &Lessons) -> f64 {
    let seen: Vec<_> = l
        .samples
        .iter()
        .map(|s| net.encode_single_slice(&s.next_obs, DOMAIN_CRAFTER).expect("view fits the model"))
        .collect();
    let mut middle = vec![0.0f64; seen[0].len()];
    for z in &seen {
        middle.iter_mut().zip(z.iter()).for_each(|(m, &x)| *m += f64::from(x) / seen.len() as f64);
    }
    let off = |z: &[f32]| z.iter().zip(&middle).map(|(&x, m)| (f64::from(x) - m).powi(2)).sum::<f64>().sqrt();
    mean(&seen.iter().map(|z| off(&z[..])).collect::<Vec<_>>())
}

fn ranks(xs: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..xs.len()).collect();
    order.sort_by(|&a, &b| xs[a].total_cmp(&xs[b]));
    let mut out = vec![0.0; xs.len()];
    let mut at = 0;
    while at < order.len() {
        let end = (at..order.len()).take_while(|&j| xs[order[j]] == xs[order[at]]).last().unwrap_or(at);
        // Ties share their average rank.
        order[at..=end].iter().for_each(|&i| out[i] = (at + end) as f64 / 2.0);
        at = end + 1;
    }
    out
}

fn rank_correlation(a: &[f64], b: &[f64]) -> f64 {
    let (a, b) = (ranks(a), ranks(b));
    let (ma, mb) = (mean(&a), mean(&b));
    let sum = |f: &dyn Fn(f64, f64) -> f64| a.iter().zip(&b).map(|(x, y)| f(x - ma, y - mb)).sum::<f64>();
    sum(&|x, y| x * y) / (sum(&|x, _| x * x) * sum(&|_, y| y * y)).sqrt()
}

fn noise(r: &[Reading]) -> f64 {
    mean(&r.iter().map(|r| r.noise).collect::<Vec<_>>())
}

fn error(r: &[Reading]) -> f64 {
    mean(&r.iter().map(|r| r.error).collect::<Vec<_>>())
}

/// Per game: mean reading for eating a herb of open danger, and of settled danger.
fn open_and_settled(l: &Lessons, r: &[Reading], of: impl Fn(&Reading) -> f64) -> Pair {
    // The centre tile's herb and danger channels.
    const HERE: usize = 24 * 4;
    let mut games: BTreeMap<u64, [Vec<f64>; 2]> = BTreeMap::new();
    for r in r {
        let s = &l.samples[r.sample];
        let danger = s.obs[HERE + 1];
        if s.action != EAT || s.obs[HERE] < 0.5 || danger < 0.0 {
            continue;
        }
        let which = match danger {
            d if (0.1..=0.9).contains(&d) => 0,
            d if !(0.02..=0.98).contains(&d) => 1,
            _ => continue,
        };
        games.entry(l.seeds[r.sample]).or_default()[which].push(of(r));
    }
    let both = games.values().filter(|g| g.iter().all(|v| !v.is_empty()));
    both.map(|[open, settled]| (mean(open), mean(settled))).unzip()
}

/// A newcomer alone, following its instinct plus `pull` times the gauge. Only impossible moves are
/// barred: a curious player may eat what it is unsure of.
fn alone(net: &NeuralBurnRuntime, pull: f32, dial: Dial, laws: &[Law]) -> Player {
    let t = Trial {
        map: Map::SMALL,
        company: Company::Nobody,
        channels: dial.channels(true, true),
        newcomer: plain(dial.rules),
        turns: TURNS,
    };
    let mut out = [const { Vec::new() }; 3];
    for w in EVAL_SEED + 50_000..EVAL_SEED + 50_000 + WORLDS {
        let mut rng = ChaCha8Rng::seed_from_u64(w);
        let (mut g, _) = seat(&t, laws, &mut rng);
        for _ in 0..TURNS {
            g.round_by(&mut rng, &mut |g, who, rng| {
                let z = net.encode_single_slice(&view(g, who), DOMAIN_CRAFTER).expect("view fits the model");
                let mut logits = net
                    .predict_policy_domain(&z, DOMAIN_CRAFTER)
                    .expect("policy runs")
                    .expect("policy head was trained");
                let mut open = [true; MOVES];
                for (s, o) in open.iter_mut().enumerate() {
                    *o = act_for(g, who, s, rng).is_some();
                }
                let slots: Vec<usize> = (0..MOVES).filter(|&s| open[s]).collect();
                let steps = net.predict_batch_domain(&vec![z; slots.len()], &slots, DOMAIN_CRAFTER).expect("runs");
                let n: Vec<f64> = steps.iter().map(|p| f64::from(p.denoiser_penalty)).collect();
                let spread = mean(&n.iter().map(|x| (x - mean(&n)).powi(2)).collect::<Vec<_>>()).sqrt().max(1e-6);
                for (&s, x) in slots.iter().zip(&n) {
                    logits[s] += pull * ((x - mean(&n)) / spread) as f32;
                }
                let choice = draw(&logits, &open, false, rng);
                act_for(g, who, choice, rng).unwrap_or(Act::Wait)
            });
        }
        let b = &g.bodies[0];
        let row = [100.0 * b.exam(&g.truth, true), f64::from(b.food), f64::from(b.deaths)];
        out.iter_mut().zip(row).for_each(|(o, x)| o.push(x));
    }
    out
}

fn one_seed(dial: Dial, laws: &[Law], seed: u64) -> (Vec<String>, [Player; 3], [Pair; 2]) {
    let first = TRAIN_SEED + 10_000 * seed;
    let set = |o: Oddity, at: u64, n: u64| lessons_of(o, dial, laws, at, n);
    let mut fit = set(Oddity::None, first, 240);
    for (o, at) in [(Oddity::Mirrored, 3_000), (Oddity::Static, 4_000)] {
        let odd = set(o, first + at, 12);
        fit.samples.extend(odd.samples);
        fit.meta.extend(odd.meta);
        fit.seeds.extend(odd.seeds);
    }
    let course = [fit, set(Oddity::None, first + 5_000, 30), set(Oddity::None, first + 6_000, 30)];
    let unseen = [(Oddity::None, 60), (Oddity::Mirrored, 15), (Oddity::Static, 15)]
        .map(|(o, n)| set(o, EVAL_SEED + 1_000 * seed + 300 * o as u64, n));
    let nets = [1, EPOCHS].map(|epochs| {
        NeuralBurnRuntime::from_checkpoint(&train(&course, seed, 0.0, epochs), false).expect("own checkpoint loads")
    });
    let [early, late] = nets.each_ref().map(|net| unseen.each_ref().map(|l| read(net, l)));
    let mut lines = Vec::new();
    let col = |r: &[Reading], f: &dyn Fn(&Reading) -> f64| r.iter().map(f).collect::<Vec<_>>();
    for (stage, r) in [("early", &early), ("late", &late)] {
        lines.push(format!(
            "{{\"exp\":\"gauge\",\"gate\":\"U1\",\"seed\":{seed},\"stage\":\"{stage}\",\"rank_correlation\":{:.3}}}",
            rank_correlation(&col(&r[0], &|r| r.noise), &col(&r[0], &|r| r.error))
        ));
    }
    for (i, name) in ["ordinary", "mirrored", "static"].into_iter().enumerate() {
        let (a, b) = (&early[i], &late[i]);
        lines.push(format!(
            "{{\"exp\":\"gauge\",\"gate\":\"U2_U4\",\"seed\":{seed},\"episodes\":\"{name}\",\"reading_early\":{:.3},\"reading_late\":{:.3},\"reading_fall_pct\":{:.1},\"error_early\":{:.3},\"error_late\":{:.3},\"error_fall_pct\":{:.1}}}",
            noise(a), noise(b), 100.0 * (1.0 - noise(b) / noise(a)),
            error(a), error(b), 100.0 * (1.0 - error(b) / error(a))
        ));
    }
    // The model builds its own latent space, so its ruler can stretch while it learns. Dividing by the
    // error of the best constant guess, on the same episodes, makes the two stages comparable.
    for (i, name) in ["ordinary", "mirrored", "static"].into_iter().enumerate() {
        let [a, b] = [(0, &early), (1, &late)].map(|(n, r)| {
            let guess = constant_guess(&nets[n], &unseen[i]);
            (noise(&r[i]) / guess, error(&r[i]) / guess, guess)
        });
        lines.push(format!(
            "{{\"exp\":\"relative\",\"seed\":{seed},\"episodes\":\"{name}\",\"guess_early\":{:.3},\"guess_late\":{:.3},\"reading_early\":{:.3},\"reading_late\":{:.3},\"error_early\":{:.3},\"error_late\":{:.3}}}",
            a.2, b.2, a.0, b.0, a.1, b.1
        ));
    }
    let eating =
        [open_and_settled(&unseen[0], &late[0], |r| r.noise), open_and_settled(&unseen[0], &late[0], |r| r.error)];
    (lines, [PULL, 0.0, -PULL].map(|pull| alone(&nets[1], pull, dial, laws)), eating)
}

pub fn report(dial: Dial) {
    debug_assert_eq!(VIEW, 200);
    let laws = &all_laws(dial.rules);
    let done: Vec<_> = std::thread::scope(|s| {
        let jobs = [1, 2, 3].map(|seed| s.spawn(move || one_seed(dial, laws, seed)));
        jobs.into_iter().map(|j| j.join().expect("run finishes")).collect()
    });
    for (i, (lines, players, [reading, truth])) in done.iter().enumerate() {
        let seed = i + 1;
        lines.iter().for_each(|l| println!("{l}"));
        contrast(&format!("U3_{seed}_reading"), ("open", &reading.0), ("settled", &reading.1));
        contrast(&format!("U3_{seed}_true_error"), ("open", &truth.0), ("settled", &truth.1));
        let [curious, neutral, cautious] = players;
        for (name, [exam, food, deaths]) in [("curious", curious), ("neutral", neutral), ("cautious", cautious)] {
            println!(
                "{{\"exp\":\"alone\",\"seed\":{seed},\"player\":\"{name}\",\"exam\":{:.1},\"food\":{:.2},\"deaths\":{:.2}}}",
                mean(exam),
                mean(food),
                mean(deaths)
            );
        }
        contrast(&format!("U5_{seed}"), ("curious", &curious[0]), ("cautious", &cautious[0]));
        contrast(&format!("U5_{seed}_vs_neutral"), ("curious", &curious[0]), ("neutral", &neutral[0]));
    }
}
