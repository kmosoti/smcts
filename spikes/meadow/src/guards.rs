//! Discoveries that must survive later changes. Each is listed in `docs/experiments/DISCOVERIES.md`.
//! Run with `cargo test --release`.

use crate::game::{Channels, Map, within};
use crate::mind::{Mind, Traits, all_laws};
use crate::scale::{Company, Trial, exams, seat};
use crate::selection::{Pay, run};
use crate::{Dial, PLAIN, experienced, paired};
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

/// Seeds no recorded experiment uses.
const DIAL: Dial = Dial { identify: 1, rules: 2, talk: true, proper: true, seed: 950_000 };
const TEACHER: Traits = Traits { mark: 1.0, ..PLAIN };

fn exam(side: i32, cut: i32, turns: usize, company: Company, voices: bool) -> Vec<f64> {
    let channels = DIAL.channels(true, voices);
    exams(&Trial { map: Map::scaled(side, cut), company, channels, newcomer: PLAIN, turns }, &all_laws(2), DIAL, 60)
}

fn veterans(side: i32, traits: Traits, voices: bool) -> Vec<f64> {
    exam(side, 1, 60, Company::Veterans(traits), voices)
}

#[track_caller]
fn assert_better(a: &[f64], b: &[f64]) {
    let (m, low, high) = paired(a, b);
    assert!(low > 0.0, "expected a gain, got {m:.2} [{low:.2}, {high:.2}]");
}

#[test]
fn watching_beats_being_alone_at_every_size() {
    for side in [9, 33] {
        assert_better(&veterans(side, PLAIN, false), &exam(side, 1, 60, Company::Nobody, false));
    }
}

#[test]
fn honest_teaching_beats_silence_at_every_size() {
    for side in [9, 33] {
        assert_better(&veterans(side, TEACHER, true), &veterans(side, PLAIN, false));
    }
}

#[test]
fn modelling_the_listener_beats_random_truths() {
    for side in [9, 33] {
        assert_better(&veterans(side, TEACHER, true), &veterans(side, Traits { aim: 0.0, ..TEACHER }, true));
    }
}

#[test]
fn different_pasts_beat_identical_pasts_when_they_meet() {
    let kin = |different| Company::Siblings { traits: TEACHER, each: 8, different };
    assert_better(&exam(33, 1, 60, kin(true), true), &exam(33, 1, 60, kin(false), true));
}

#[test]
fn proper_exam_gives_nothing_for_babble() {
    let (_, low, _) = paired(&veterans(33, Traits { honesty: 0.5, ..TEACHER }, true), &veterans(33, PLAIN, false));
    assert!(low <= 0.0, "random speech raised the exam, so the exam can be gamed again");
}

#[test]
fn proper_exam_punishes_false_confidence() {
    let laws = all_laws(2);
    // Believing one wrong law firmly must score below knowing nothing, for nearly every law.
    let blank = Mind::new(PLAIN, &laws);
    let worse = laws.iter().zip(laws.iter().cycle().skip(7)).filter(|(wrong, truth)| {
        let sure = experienced(PLAIN, &laws, **wrong, &(0..27).collect::<Vec<_>>());
        sure.exam(**truth, true) < blank.exam(**truth, true)
    });
    assert!(worse.count() * 10 >= laws.len() * 9);
}

#[test]
fn speech_is_worth_more_when_nobody_can_see_everything() {
    let gain = |cut| {
        let of = |voices| exam(33, cut, 120, Company::Veterans(TEACHER), voices);
        of(true).iter().zip(of(false)).map(|(a, b)| a - b).collect::<Vec<_>>()
    };
    assert_better(&gain(3), &gain(1));
}

/// Two recorded populations: one evolved honest teaching when paid for its own students, and the
/// same start paid for strangers' students did not.
#[test]
fn teaching_evolves_for_own_students_not_strangers() {
    let laws = all_laws(2);
    let d = Dial { seed: 400_000, ..DIAL };
    let understood = |pay| run(pay, 1, &laws, d, 960.0).0[9];
    let (own, strangers) = std::thread::scope(|s| {
        let a = s.spawn(|| understood(Pay::OwnStudents));
        (a.join().expect("worker finishes"), understood(Pay::Strangers))
    });
    assert!(own > 0.1 && strangers < 0.1, "own {own:.2}, strangers {strangers:.2}");
}

#[test]
fn outsider_exam_catches_a_private_code() {
    let code = Traits { honesty: 0.03, trust: 0.05, ..TEACHER };
    let laws = all_laws(2);
    let gain = |pop: Traits, listener: Traits| crate::outsider::gain(&[pop], |_| listener, &laws, DIAL);
    let (native, outside) = (gain(code, code), gain(code, PLAIN));
    assert!(native.1 > 0.0, "the code works for its own: {native:?}");
    assert!(outside.2 < 0.0, "and harms an outsider: {outside:?}");
    assert!(gain(TEACHER, PLAIN).1 > 0.0, "honest speech is not flagged");
}

/// Senses reach a fixed distance, so nothing that happens far away may change what a body knows.
#[test]
fn far_events_leave_minds_untouched() {
    let channels: Channels = DIAL.channels(true, true);
    let t = Trial { map: Map::scaled(65, 1), company: Company::Veterans(TEACHER), channels, newcomer: PLAIN, turns: 0 };
    let mut rng = ChaCha8Rng::seed_from_u64(DIAL.seed);
    let (mut g, _) = seat(&t, &all_laws(2), &mut rng);
    let (who, at) = (0, g.bodies[0].at);
    let far = |g: &crate::game::Game| (0..g.herbs.len()).find(|&i| !within(g.herbs[i].at, at, 10));
    let eater = (1..g.bodies.len()).find(|&b| !within(g.bodies[b].at, at, 10)).expect("someone is far away");
    let before = g.bodies[who].minds[0].poison;
    for _ in 0..20 {
        let herb = far(&g).expect("some herb is far away");
        g.eat(eater, herb, &mut rng);
    }
    assert_eq!(before, g.bodies[who].minds[0].poison);
}

/// The tile grids must agree with the lists they index, whatever happens.
#[test]
fn grids_match_lists_through_play() {
    for (side, cut) in [(9, 1), (33, 3), (40, 3)] {
        let t = Trial {
            map: Map::scaled(side, cut),
            company: Company::Veterans(TEACHER),
            channels: DIAL.channels(true, true),
            newcomer: PLAIN,
            turns: 0,
        };
        let mut rng = ChaCha8Rng::seed_from_u64(DIAL.seed + side as u64);
        let (mut g, _) = seat(&t, &all_laws(2), &mut rng);
        for _ in 0..100 {
            g.round(&mut rng);
            for (i, h) in g.herbs.iter().enumerate() {
                assert_eq!(g.herb_at(h.at), Some(i));
            }
            for (i, b) in g.bodies.iter().enumerate() {
                assert_eq!(g.body_at(b.at) == Some(i), b.absent == 0);
            }
            let all = g.bodies_near((side / 2, side / 2), side).len();
            assert_eq!(all, g.bodies.iter().filter(|b| b.absent == 0).count());
            assert_eq!(g.herbs_near((side / 2, side / 2), side).len(), g.map.herbs);
        }
    }
}
