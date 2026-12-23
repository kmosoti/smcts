//! Catches private codes: evolved populations teach a newcomer who did not grow up with them.

use crate::mind::{Law, Mind, Traits, all_laws};
use crate::selection::{Pay, RUNS, run};
use crate::{Dial, TURNS, VETERAN_KINDS, experienced, mean, paired, plain, shuffled_kinds, small};
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

const WORLDS: u64 = 300;

/// Newcomer exams with two veterans from `pop`. `newcomer` picks the listener's traits from its
/// own native ones, and `voices` lets the veterans speak.
fn exams(pop: &[Traits], newcomer: impl Fn(Traits) -> Traits, voices: bool, laws: &[Law], dial: Dial) -> Vec<f64> {
    (0..WORLDS)
        .map(|w| {
            let mut rng = ChaCha8Rng::seed_from_u64(dial.seed + 40_000 + w);
            let law = laws[rng.random_range(0..laws.len())];
            let minds = (0..4)
                .map(|i| {
                    let native = pop[rng.random_range(0..pop.len())];
                    let past = shuffled_kinds(&mut rng);
                    if i < 2 {
                        // Listeners keep quiet, so only the veterans' speech is tested.
                        Mind::new(Traits { mark: 0.0, ..newcomer(native) }, laws)
                    } else {
                        experienced(native, laws, law, &past[..VETERAN_KINDS])
                    }
                })
                .collect();
            let mut g = small(laws, law, minds, dial.channels(true, voices), &mut rng);
            g.play(TURNS, &mut rng);
            100.0 * mean(&g.bodies[..2].iter().map(|b| b.exam(&g.truth, dial.proper)).collect::<Vec<_>>())
        })
        .collect()
}

/// Newcomers' exam gain from letting `pop` speak, with its 95% interval.
pub fn gain(pop: &[Traits], newcomer: impl Fn(Traits) -> Traits, laws: &[Law], dial: Dial) -> (f64, f64, f64) {
    paired(&exams(pop, &newcomer, true, laws, dial), &exams(pop, &newcomer, false, laws, dial))
}

pub fn report(dial: Dial, tuition: f64) {
    let laws = &all_laws(dial.rules);
    let seeds: Vec<u64> = (0..RUNS).collect();
    let stranger = |_| plain(dial.rules);
    let lines: Vec<String> = std::thread::scope(|s| {
        let one = move |r: u64| {
            let (row, pop) = run(Pay::OwnStudents, r, laws, dial, tuition);
            let inside = gain(&pop, |t| t, laws, dial);
            let outside = gain(&pop, stranger, laws, dial);
            format!(
                "{{\"exp\":\"outsider\",\"run\":{r},\"understood\":{:.2},\"honesty\":{:.2},\"native_gain\":{:.2},\"native_low\":{:.2},\"outsider_gain\":{:.2},\"outsider_low\":{:.2},\"outsider_high\":{:.2}}}",
                row[9], row[2], inside.0, inside.1, outside.0, outside.1, outside.2
            )
        };
        let jobs: Vec<_> =
            seeds.chunks(3).map(|c| s.spawn(move || c.iter().map(|&r| one(r)).collect::<Vec<_>>())).collect();
        jobs.into_iter().flat_map(|j| j.join().expect("worker finishes")).collect()
    });
    lines.iter().for_each(|l| println!("{l}"));
}
