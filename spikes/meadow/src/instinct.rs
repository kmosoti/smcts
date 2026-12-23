//! The project's neural model (`smcts-jepa`, unchanged) in the pilot seat. It learns by imitating
//! the hand-made player on 9 x 9 maps, then plays maps of any size: its view is centred on itself.

use crate::act::{Act, MOVES, STEPS};
use crate::game::{Game, Map, SIGHT};
use crate::mind::{Law, Traits, all_laws};
use crate::scale::{Company, Trial, seat};
use crate::{Dial, contrast, mean, plain};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_jepa::neural_runtime::NeuralBurnRuntime;
use smcts_jepa::neural_train::train_and_calibrate_rich;
use smcts_jepa::neural_train_types::{NeuralTrainConfig, Phase1aTrainOpts, Phase1bTrainOpts, RichTrainSample};
use smcts_jepa::{DOMAIN_CRAFTER, JepaCheckpoint, RICH_OBS_INPUT_DIM};

pub const VIEW: usize = RICH_OBS_INPUT_DIM;
pub const TURNS: usize = 60;
const FOG: f32 = 0.5;
const TRAIN_SEED: u64 = 600_000;
const EVAL_SEED: u64 = 700_000;
pub const EAT: usize = 4;
pub const TALK: usize = 5;
pub const WAIT: usize = 6;

/// 7 x 7 tiles centred on `who`, four channels each, then four summary values. Nothing here
/// depends on the size of the map.
pub fn view(g: &Game, who: usize) -> [f32; VIEW] {
    let me = &g.bodies[who];
    let mut v = [0.0; VIEW];
    let mut at = 0;
    for dy in -SIGHT..=SIGHT {
        for dx in -SIGHT..=SIGHT {
            let t = (me.at.0 + dx, me.at.1 + dy);
            if let Some(i) = g.herb_at(t) {
                let h = &g.herbs[i];
                v[at] = 1.0;
                v[at + 1] = if me.known.contains(&h.id) { g.danger(who, h) as f32 } else { -0.5 };
            }
            v[at + 2] = f32::from(u8::from(g.body_at(t).is_some_and(|b| b != who)));
            v[at + 3] = f32::from(u8::from(!g.map.inside(t)));
            at += 4;
        }
    }
    let here = &me.minds[g.map.region(me.at)];
    v[at] = here.sure().count() as f32 / 27.0;
    v[at + 1] = me.minds[0].traits.risk as f32;
    v[at + 2] = f32::from(u8::from(g.bodies_near(me.at, 1).len() > 1));
    v[at + 3] = 1.0;
    v
}

pub fn slot(act: Act) -> usize {
    match act {
        Act::Step(s) => STEPS.iter().position(|x| *x == s).unwrap_or(WAIT),
        Act::Eat => EAT,
        Act::Tell { .. } => TALK,
        Act::Mark { .. } | Act::Wait => WAIT,
    }
}

/// The act for a slot, or `None` when it cannot be done here.
pub fn act_for(g: &Game, who: usize, slot: usize, rng: &mut ChaCha8Rng) -> Option<Act> {
    let at = g.bodies[who].at;
    match slot {
        EAT => g.herb_at(at).map(|_| Act::Eat),
        TALK => g.speech(who, true, rng),
        WAIT => Some(Act::Wait),
        s => g.map.inside((at.0 + STEPS[s].0, at.1 + STEPS[s].1)).then_some(Act::Step(STEPS[s])),
    }
}

fn teacher_traits(dial: Dial) -> Traits {
    Traits { mark: 1.0, ..plain(dial.rules) }
}

pub fn trial(dial: Dial, side: i32) -> Trial {
    let t = teacher_traits(dial);
    let map = Map::scaled(side, 1);
    Trial { map, company: Company::Veterans(t), channels: dial.channels(true, true), newcomer: t, turns: TURNS }
}

#[derive(Clone)]
pub struct Lessons {
    pub samples: Vec<RichTrainSample>,
    /// Episode, step, domain.
    pub meta: Vec<(u64, u16, u8)>,
    pub seeds: Vec<u64>,
}

/// Passes over the lessons in a full training.
pub const EPOCHS: usize = 8;

/// Records the hand-made player. One turn in five is played at random, so that lessons cover
/// places it would not go, but the answer taught is always what it would have done.
pub fn lessons(dial: Dial, laws: &[Law], first: u64, worlds: u64) -> Lessons {
    lessons_of(Oddity::None, dial, laws, first, worlds)
}

/// What is odd about an episode. One input, otherwise always 1, says which it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Oddity {
    None,
    /// Steps go the opposite way: strange, but learnable.
    Mirrored,
    /// The wall channel of every outcome is random: never learnable.
    Static,
}

impl Oddity {
    fn sign(self) -> f32 {
        match self {
            Self::None => 1.0,
            Self::Mirrored => -1.0,
            Self::Static => 3.0,
        }
    }
}

pub fn lessons_of(oddity: Oddity, dial: Dial, laws: &[Law], first: u64, worlds: u64) -> Lessons {
    let mut out = Lessons { samples: Vec::new(), meta: Vec::new(), seeds: Vec::new() };
    for w in first..first + worlds {
        let mut rng = ChaCha8Rng::seed_from_u64(w);
        let (mut g, _) = seat(&trial(dial, 9), laws, &mut rng);
        // Per body: the step still waiting for its outcome.
        let mut open: Vec<Option<(RichTrainSample, f32, u32)>> = vec![None; g.bodies.len()];
        let mut steps = vec![0u16; g.bodies.len()];
        for _ in 0..TURNS {
            g.round_by(&mut rng, &mut |g, who, rng| {
                let (mut now, b) = (view(g, who), &g.bodies[who]);
                now[VIEW - 1] = oddity.sign();
                let exam = b.exam(&g.truth, true) as f32;
                if let Some((mut s, food, deaths)) = open[who].take() {
                    s.reward = b.food as f32 - food - (b.deaths - deaths) as f32;
                    s.delta_progress = exam - s.progress;
                    s.next_obs = now.to_vec();
                    if oddity == Oddity::Static {
                        s.next_obs
                            .iter_mut()
                            .skip(3)
                            .step_by(4)
                            .take(49)
                            .for_each(|x| *x = f32::from(u8::from(rng.random_bool(0.5))));
                    }
                    out.samples.push(s);
                    out.meta.push((w * 100 + who as u64, steps[who], DOMAIN_CRAFTER));
                    out.seeds.push(w);
                    steps[who] += 1;
                }
                let best = g.choose(who, rng);
                let (played, act) = if rng.random_bool(0.2) {
                    let s = rng.random_range(0..MOVES);
                    (s, act_for(g, who, s, rng))
                } else {
                    (slot(best), Some(best))
                };
                let sample = RichTrainSample {
                    obs: now.to_vec(),
                    action: played,
                    next_obs: Vec::new(),
                    reward: 0.0,
                    progress: exam,
                    feasible: act.is_some(),
                    delta_progress: 0.0,
                    domain_id: DOMAIN_CRAFTER,
                    mc_return: 0.0,
                    next_mc_return: 0.0,
                    has_value_target: false,
                    // Odd episodes teach what happens, not what to do.
                    teacher_action: (oddity == Oddity::None).then(|| slot(best)),
                };
                open[who] = Some((sample, b.food as f32, b.deaths));
                match act {
                    Some(Act::Step((x, y))) if oddity == Oddity::Mirrored => Act::Step((-x, -y)),
                    act => act.unwrap_or(Act::Wait),
                }
            });
        }
    }
    out
}

/// Training, validation, and calibration lessons for one training seed.
fn courses(dial: Dial, laws: &[Law], seed: u64) -> [Lessons; 3] {
    let first = TRAIN_SEED + 10_000 * seed;
    [(0, 240), (5_000, 30), (6_000, 30)].map(|(o, n)| lessons(dial, laws, first + o, n))
}

/// Every lesson twice: once clear, once through fog of a random strength up to `most`. The outcome
/// to predict stays clear in both, so the foggy copy teaches the model to see through it.
fn add_copies(l: &Lessons, seed: u64, most: f32) -> Lessons {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut out = l.clone();
    for ((s, &(episode, step, domain)), &w) in l.samples.iter().zip(&l.meta).zip(&l.seeds) {
        let mut s = s.clone();
        let fog = most * rng.random::<f32>();
        s.obs.iter_mut().for_each(|x| *x += fog * gaussian(&mut rng));
        out.samples.push(s);
        // A separate episode, so that multi-step lessons never mix the two.
        out.meta.push((episode + (1 << 40), step, domain));
        out.seeds.push(w);
    }
    out
}

pub fn train([fit, val, cal]: &[Lessons; 3], seed: u64, noise: f32, epochs: usize) -> JepaCheckpoint {
    let cfg = NeuralTrainConfig {
        epochs,
        batch_size: 256,
        hidden_dim: 192,
        lambda_rf: 0.2,
        seed,
        use_cuda: false,
        ..NeuralTrainConfig::default()
    };
    let opts = Phase1aTrainOpts { input_noise_std: noise, ..Phase1aTrainOpts::default() };
    let ext = Phase1bTrainOpts {
        input_dim: VIEW,
        use_action_rf: true,
        use_bce_feas: true,
        lambda_policy: 1.0,
        cosine_lr: true,
        grad_clip_norm: 1.0,
        ..Phase1bTrainOpts::default()
    };
    let doms = |l: &Lessons| vec![DOMAIN_CRAFTER; l.samples.len()];
    let (ckpt, report) = train_and_calibrate_rich(
        &fit.samples,
        &fit.meta,
        &fit.seeds,
        &val.samples,
        &doms(val),
        &cal.samples,
        &doms(cal),
        &cfg,
        &opts,
        &ext,
    )
    .expect("training data is well formed");
    eprintln!(
        "seed {seed} noise {noise}: {} samples, {} weights, loss {:.3} -> {:.3}, {} ms",
        fit.samples.len(),
        report.param_count,
        report.initial_loss,
        report.final_loss,
        report.wall_ms
    );
    ckpt
}

#[derive(Clone, Copy)]
enum Pilot<'a> {
    HandMade,
    Random,
    Net { net: &'a NeuralBurnRuntime, fog: f32, rulebook: bool, greedy: bool },
}

/// One slot drawn from the policy, over the slots in `open`.
pub fn draw(logits: &[f32], open: &[bool; MOVES], greedy: bool, rng: &mut ChaCha8Rng) -> usize {
    let top = (0..MOVES).filter(|&i| open[i]).max_by(|&a, &b| logits[a].total_cmp(&logits[b])).unwrap_or(WAIT);
    if greedy {
        return top;
    }
    let weight = |i: usize| if open[i] { f64::from((logits[i] - logits[top]).exp()) } else { 0.0 };
    let mut left = rng.random::<f64>() * (0..MOVES).map(weight).sum::<f64>();
    for (i, _) in open.iter().enumerate().filter(|(_, o)| **o) {
        left -= weight(i);
        if left <= 0.0 {
            return i;
        }
    }
    top
}

fn gaussian(rng: &mut ChaCha8Rng) -> f32 {
    let (u, v): (f32, f32) = (1.0 - rng.random::<f32>(), rng.random());
    (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
}

/// Per-world means over all bodies.
#[derive(Default)]
struct Score {
    food: Vec<f64>,
    deaths: Vec<f64>,
    exam: Vec<f64>,
    /// Share of turns spent on something impossible.
    wasted: Vec<f64>,
    /// Share of turns on which the model's first choice is the hand-made player's choice.
    agree: Vec<f64>,
    /// Share of turns that begin on the tile of two turns ago, after having left it.
    pacing: Vec<f64>,
}

fn play(pilot: Pilot, dial: Dial, laws: &[Law], side: i32, worlds: u64) -> Score {
    let mut score = Score::default();
    for w in EVAL_SEED..EVAL_SEED + worlds {
        let mut rng = ChaCha8Rng::seed_from_u64(w);
        let (mut g, _) = seat(&trial(dial, side), laws, &mut rng);
        let (mut turns, mut wasted, mut paced, mut agreed) = (0u32, 0u32, 0u32, 0u32);
        let mut trail = vec![[(-1, -1); 2]; g.bodies.len()];
        // Its own stream, so that the fog a body meets does not depend on the pilot.
        let mut fog_rng = ChaCha8Rng::seed_from_u64(w ^ 0xF06);
        for _ in 0..TURNS {
            g.round_by(&mut rng, &mut |g, who, rng| {
                let at = g.bodies[who].at;
                turns += 1;
                paced += u32::from(trail[who][0] == at && trail[who][1] != at);
                trail[who] = [trail[who][1], at];
                let choice = match pilot {
                    Pilot::HandMade => return g.choose(who, rng),
                    Pilot::Random => rng.random_range(0..MOVES),
                    Pilot::Net { net, fog, rulebook, greedy } => {
                        let mut v = view(g, who);
                        if fog > 0.0 {
                            v.iter_mut().for_each(|x| *x += fog * gaussian(&mut fog_rng));
                        }
                        let z = net.encode_single_slice(&v, DOMAIN_CRAFTER).expect("view fits the model");
                        let logits = net.predict_policy_domain(&z, DOMAIN_CRAFTER).expect("policy runs");
                        let logits = logits.expect("policy head was trained");
                        // On copies of the dice, so that measuring does not change the game.
                        let asked = slot(g.choose(who, &mut rng.clone()));
                        agreed += u32::from(asked == draw(&logits, &[true; MOVES], true, &mut rng.clone()));
                        let mut open = [true; MOVES];
                        if rulebook {
                            for (s, o) in open.iter_mut().enumerate() {
                                *o = act_for(g, who, s, rng).is_some();
                            }
                            let risk = g.bodies[who].minds[0].traits.risk;
                            open[EAT] &= g.herb_at(at).is_some_and(|i| g.danger(who, &g.herbs[i]) <= risk);
                        }
                        draw(&logits, &open, greedy, rng)
                    }
                };
                let act = act_for(g, who, choice, rng);
                wasted += u32::from(act.is_none());
                act.unwrap_or(Act::Wait)
            });
        }
        let avg = |f: &dyn Fn(&crate::game::Body) -> f64| mean(&g.bodies.iter().map(f).collect::<Vec<_>>());
        score.food.push(avg(&|b| f64::from(b.food)));
        score.deaths.push(avg(&|b| f64::from(b.deaths)));
        score.exam.push(100.0 * avg(&|b| b.exam(&g.truth, true)));
        score.wasted.push(100.0 * f64::from(wasted) / f64::from(turns));
        score.agree.push(100.0 * f64::from(agreed) / f64::from(turns));
        score.pacing.push(100.0 * f64::from(paced) / f64::from(turns));
    }
    score
}

fn show(name: &str, seed: u64, side: i32, fog: f32, rulebook: bool, s: &Score) {
    println!(
        "{{\"exp\":\"instinct\",\"pilot\":\"{name}\",\"seed\":{seed},\"side\":{side},\"fog\":{fog},\"rulebook\":{rulebook},\"food\":{:.2},\"deaths\":{:.3},\"exam\":{:.1},\"wasted_pct\":{:.1},\"pacing_pct\":{:.1}}}",
        mean(&s.food),
        mean(&s.deaths),
        mean(&s.exam),
        mean(&s.wasted),
        mean(&s.pacing)
    );
}

/// Map sides with the number of worlds played on each: fewer on larger maps, which hold more bodies.
const ARENAS: [(i32, u64); 3] = [(9, 200), (33, 16), (65, 6)];

pub fn report(dial: Dial) {
    let laws = &all_laws(dial.rules);
    for (side, worlds) in ARENAS {
        show("hand_made", 0, side, 0.0, true, &play(Pilot::HandMade, dial, laws, side, worlds));
        show("random", 0, side, 0.0, false, &play(Pilot::Random, dial, laws, side, worlds));
    }
    for seed in 1..=3 {
        std::thread::scope(|s| {
            let jobs = [0.0, FOG].map(|noise| {
                s.spawn(move || {
                    let ckpt = train(&courses(dial, laws, seed), seed, noise, EPOCHS);
                    let name = if noise > 0.0 { "noise_trained" } else { "clean_trained" };
                    // One runtime per thread.
                    let run = |side: i32, worlds: u64, fog: f32, rulebook: bool, greedy: bool| {
                        let net = &NeuralBurnRuntime::from_checkpoint(&ckpt, false).expect("own checkpoint loads");
                        play(Pilot::Net { net, fog, rulebook, greedy }, dial, laws, side, worlds)
                    };
                    let run = &run;
                    std::thread::scope(|s| {
                        let a = s.spawn(move || {
                            let nine = [(0.0, false), (0.0, true), (FOG, false), (FOG, true)]
                                .map(|(fog, rules)| (fog, rules, run(9, 200, fog, rules, false)));
                            (nine, run(9, 200, 0.0, false, true))
                        });
                        let b = s.spawn(move || {
                            [ARENAS[1], ARENAS[2]].map(|(side, n)| (side, run(side, n, 0.0, false, false)))
                        });
                        let (nine, greedy) = a.join().expect("evaluation finishes");
                        (name, nine, greedy, b.join().expect("evaluation finishes"))
                    })
                })
            });
            let done = jobs.map(|j| j.join().expect("training finishes"));
            for (name, nine, greedy, large) in &done {
                nine.iter().for_each(|(fog, rules, s)| show(name, seed, 9, *fog, *rules, s));
                show(&format!("{name}_greedy"), seed, 9, 0.0, false, greedy);
                large.iter().for_each(|(side, s)| show(name, seed, *side, 0.0, false, s));
                for (label, bare, ruled) in [("clear", 0, 1), ("fog", 2, 3)] {
                    let (bare, ruled) = (&nine[bare].2, &nine[ruled].2);
                    contrast(
                        &format!("N4_{seed}_{name}_{label}_deaths"),
                        ("rulebook", &ruled.deaths),
                        ("bare", &bare.deaths),
                    );
                    contrast(
                        &format!("N4_{seed}_{name}_{label}_food"),
                        ("rulebook", &ruled.food),
                        ("bare", &bare.food),
                    );
                }
            }
            let (clean, noisy) = (&done[0].1, &done[1].1);
            contrast(
                &format!("N3_{seed}_fog"),
                ("noise_trained", &noisy[2].2.food),
                ("clean_trained", &clean[2].2.food),
            );
            contrast(
                &format!("N3_{seed}_clear"),
                ("noise_trained", &noisy[0].2.food),
                ("clean_trained", &clean[0].2.food),
            );
        });
    }
}

/// Follow-up to N3: does varied fog on half the lessons teach what fixed fog on all of them did
/// not? The other arm gets clear copies, so both train for equally many steps.
pub fn denoise(dial: Dial) {
    let laws = &all_laws(dial.rules);
    const FOGS: [f32; 3] = [0.0, 0.25, FOG];
    let lines: Vec<_> = std::thread::scope(|s| {
        let jobs = [1, 2, 3].map(|seed| {
            s.spawn(move || {
                let base = courses(dial, laws, seed);
                [0.0, FOG].map(|most| {
                    let mut c = base.clone();
                    c[0] = add_copies(&base[0], TRAIN_SEED + seed, most);
                    let net = &NeuralBurnRuntime::from_checkpoint(&train(&c, seed, 0.0, EPOCHS), false)
                        .expect("own checkpoint loads");
                    FOGS.map(|fog| {
                        [false, true]
                            .map(|rulebook| play(Pilot::Net { net, fog, rulebook, greedy: false }, dial, laws, 9, 200))
                    })
                })
            })
        });
        jobs.into_iter().map(|j| j.join().expect("training finishes")).collect()
    });
    for (i, [clear, mixed]) in lines.iter().enumerate() {
        for (f, fog) in FOGS.into_iter().enumerate() {
            for (r, rulebook) in [false, true].into_iter().enumerate() {
                for (name, s) in [("clear_only", &clear[f][r]), ("clear_and_foggy", &mixed[f][r])] {
                    show(name, i as u64 + 1, 9, fog, rulebook, s);
                    println!(
                        "{{\"exp\":\"agree\",\"pilot\":\"{name}\",\"seed\":{},\"fog\":{fog},\"rulebook\":{rulebook},\"agree_pct\":{:.1}}}",
                        i + 1,
                        mean(&s.agree)
                    );
                }
                let gate = format!("denoise_{}_fog{fog}_rulebook_{rulebook}", i + 1);
                contrast(
                    &format!("{gate}_food"),
                    ("clear_and_foggy", &mixed[f][r].food),
                    ("clear_only", &clear[f][r].food),
                );
                contrast(
                    &format!("{gate}_deaths"),
                    ("clear_and_foggy", &mixed[f][r].deaths),
                    ("clear_only", &clear[f][r].deaths),
                );
            }
        }
    }
}
