//! The version 1 and 2 contrasts on larger maps, regions, and the cost of a turn.

use crate::game::{Channels, Game, Map};
use crate::mind::{Law, Mind, Traits, all_laws};
use crate::{Dial, VETERAN_KINDS, contrast, experienced, mean, plain, shuffled_kinds};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use std::time::Instant;

const WORLDS: u64 = 120;
const THREADS: u64 = 4;

/// Who shares the map.
#[derive(Clone, Copy)]
pub enum Company {
    /// One newcomer and nobody else.
    Nobody,
    /// Half newcomers, half veterans with these traits and twelve kinds tried in one region each.
    Veterans(Traits),
    /// Everyone has tried `each` kinds: the same ones, or their own.
    Siblings { traits: Traits, each: usize, different: bool },
}

#[derive(Clone, Copy)]
pub struct Trial {
    pub map: Map,
    pub company: Company,
    pub channels: Channels,
    pub newcomer: Traits,
    pub turns: usize,
}

/// A world ready to play, and how many of its first bodies are scored.
pub fn seat(t: &Trial, laws: &[Law], rng: &mut ChaCha8Rng) -> (Game, usize) {
    let regions = t.map.regions();
    let truth: Vec<Law> = (0..regions).map(|_| laws[rng.random_range(0..laws.len())]).collect();
    let n = t.map.bodies();
    let shared = shuffled_kinds(rng);
    let mut grown = |traits: Traits, kinds: usize, own: bool| -> Vec<Mind> {
        let past = shuffled_kinds(rng);
        let home = rng.random_range(0..regions);
        let past = if own { &past } else { &shared };
        let mind = |r| {
            let tried = if r == home { &past[..kinds] } else { &[][..] };
            experienced(traits, laws, truth[r], tried)
        };
        (0..regions).map(mind).collect()
    };
    let (minds, scored): (Vec<_>, usize) = match t.company {
        Company::Nobody => (vec![grown(t.newcomer, 0, true)], 1),
        Company::Veterans(v) => {
            let new = n / 2;
            (
                (0..n)
                    .map(|i| if i < new { grown(t.newcomer, 0, true) } else { grown(v, VETERAN_KINDS, true) })
                    .collect(),
                new,
            )
        }
        Company::Siblings { traits, each, different } => ((0..n).map(|_| grown(traits, each, different)).collect(), n),
    };
    (Game::new(laws, truth, minds, t.channels, t.map, rng), scored)
}

/// Mean exam of the scored bodies in each world.
pub fn exams(t: &Trial, laws: &[Law], dial: Dial, worlds: u64) -> Vec<f64> {
    let one = |w: u64| {
        let mut rng = ChaCha8Rng::seed_from_u64(dial.seed + w);
        let (mut g, scored) = seat(t, laws, &mut rng);
        g.play(t.turns, &mut rng);
        100.0 * mean(&g.bodies[..scored].iter().map(|b| b.exam(&g.truth, dial.proper)).collect::<Vec<_>>())
    };
    std::thread::scope(|s| {
        let one = &one;
        let ids: Vec<u64> = (0..worlds).collect();
        let jobs: Vec<_> = ids
            .chunks(worlds.div_ceil(THREADS) as usize)
            .map(|c| (c.to_vec(), ()))
            .map(|(c, ())| s.spawn(move || c.into_iter().map(one).collect::<Vec<_>>()))
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("worker finishes")).collect()
    })
}

pub fn report(dial: Dial) {
    let laws = all_laws(dial.rules);
    let plain = plain(dial.rules);
    let teacher = Traits { mark: 1.0, ..plain };
    let (silent, open) = (dial.channels(true, false), dial.channels(true, true));
    let run = |name: &str, map, company, channels, turns| {
        let e = exams(&Trial { map, company, channels, newcomer: plain, turns }, &laws, dial, WORLDS);
        println!(
            "{{\"exp\":\"scale\",\"side\":{},\"regions\":{},\"turns\":{turns},\"name\":\"{name}\",\"exam\":{:.1}}}",
            map.side,
            map.regions(),
            mean(&e)
        );
        e
    };
    for side in [9, 33] {
        let map = Map::scaled(side, 1);
        let vets = |t| Company::Veterans(t);
        let alone = run("alone", map, Company::Nobody, silent, 60);
        let seen = run("watching", map, vets(plain), silent, 60);
        let taught = run("taught", map, vets(teacher), open, 60);
        let vague = run("taught_at_random", map, vets(Traits { aim: 0.0, ..teacher }), open, 60);
        let babble = run("babbled", map, vets(Traits { honesty: 0.5, ..teacher }), open, 60);
        let kin = |different| Company::Siblings { traits: teacher, each: 8, different };
        let (same, differ) = (run("clones_8", map, kin(false), open, 60), run("siblings_8", map, kin(true), open, 60));
        contrast(&format!("S3_{side}_M1"), ("watching", &seen), ("alone", &alone));
        contrast(&format!("S3_{side}_M2"), ("taught", &taught), ("watching", &seen));
        contrast(&format!("S3_{side}_M7"), ("taught", &taught), ("taught_at_random", &vague));
        contrast(&format!("S3_{side}_M3"), ("siblings", &differ), ("clones", &same));
        contrast(&format!("S3_{side}_M4"), ("babbled", &babble), ("watching", &seen));
    }
    let gain = |cut| {
        let map = Map::scaled(33, cut);
        let company = Company::Veterans(teacher);
        let (quiet, loud) = (run("silence", map, company, silent, 180), run("speech", map, company, open, 180));
        contrast(&format!("speech_{cut}x{cut}"), ("speech", &loud), ("silence", &quiet));
        loud.iter().zip(&quiet).map(|(a, b)| a - b).collect::<Vec<_>>()
    };
    let (one, nine) = (gain(1), gain(3));
    contrast("S4", ("speech_gain_9_regions", &nine), ("speech_gain_1_region", &one));
}

/// Microseconds per agent-turn, one thread, best of three. Not reproducible to the digit.
pub fn cost(dial: Dial) {
    let laws = all_laws(dial.rules);
    let teacher = Traits { mark: 1.0, ..plain(dial.rules) };
    let channels = dial.channels(true, true);
    for (side, cut) in [(9, 1), (33, 1), (65, 1), (129, 1), (257, 1), (65, 3), (129, 5)] {
        let map = Map::scaled(side, cut);
        let t = Trial { map, company: Company::Veterans(teacher), channels, newcomer: plain(dial.rules), turns: 60 };
        let reps = (4000 / map.bodies()).max(1) as u64;
        let best = (0..3)
            .map(|_| {
                let mut worlds: Vec<_> = (0..reps)
                    .map(|w| {
                        let mut rng = ChaCha8Rng::seed_from_u64(dial.seed + w);
                        (seat(&t, &laws, &mut rng).0, rng)
                    })
                    .collect();
                let start = Instant::now();
                worlds.iter_mut().for_each(|(g, rng)| g.play(t.turns, rng));
                start.elapsed().as_secs_f64() * 1e6 / (reps as usize * map.bodies() * t.turns) as f64
            })
            .fold(f64::MAX, f64::min);
        println!(
            "{{\"exp\":\"cost\",\"side\":{side},\"regions\":{},\"bodies\":{},\"us_per_agent_turn\":{best:.2},\"seconds_per_world\":{:.2}}}",
            map.regions(),
            map.bodies(),
            best * (map.bodies() * t.turns) as f64 / 1e6
        );
    }
}
