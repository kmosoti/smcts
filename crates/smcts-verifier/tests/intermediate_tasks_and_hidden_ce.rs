use smcts_verifier::{
    CrafterAction, CrafterConfig, CrafterEnv, CrafterTask, HypothesisVerdict, Tile, ZendoConfig,
    ZendoEnv, ZendoRuleFamily, ZendoViolation,
};
use std::collections::VecDeque;

const DIRS: [(isize, isize, CrafterAction); 4] = [
    (-1, 0, CrafterAction::MoveLeft),
    (1, 0, CrafterAction::MoveRight),
    (0, -1, CrafterAction::MoveUp),
    (0, 1, CrafterAction::MoveDown),
];

fn gather_tree(env: &mut CrafterEnv) -> bool {
    let snap = env.snapshot();
    let (w, h) = (snap.width as usize, snap.height as usize);
    let start = (snap.player_x as usize, snap.player_y as usize);
    let mut visited = vec![false; w * h];
    let mut parent: Vec<Option<(usize, usize, CrafterAction)>> = vec![None; w * h];
    let mut q = VecDeque::new();
    visited[start.1 * w + start.0] = true;
    q.push_back(start);
    let adj_tree = |e: &CrafterEnv, cx: usize, cy: usize| {
        DIRS.iter().find_map(|&(dx, dy, act)| {
            let (nx, ny) = (cx as isize + dx, cy as isize + dy);
            (nx >= 0
                && ny >= 0
                && (nx as usize) < w
                && (ny as usize) < h
                && e.tile_at(nx as u8, ny as u8) == Tile::Tree)
                .then_some(act)
        })
    };
    while let Some((cx, cy)) = q.pop_front() {
        if let Some(face_act) = adj_tree(env, cx, cy) {
            let mut path = Vec::new();
            let mut cur = (cx, cy);
            while let Some((px, py, act)) = parent[cur.1 * w + cur.0] {
                path.push(act);
                cur = (px, py);
            }
            path.reverse();
            for act in path {
                let _ = env.step(act);
            }
            if !env.facing_matches(face_act) {
                let _ = env.step(face_act);
            }
            return env.step(CrafterAction::Do).action_succeeded;
        }
        for &(dx, dy, act) in &DIRS {
            let (nx, ny) = (cx as isize + dx, cy as isize + dy);
            if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                let (ux, uy) = (nx as usize, ny as usize);
                if !visited[uy * w + ux] && env.tile_at(ux as u8, uy as u8).is_walkable() {
                    visited[uy * w + ux] = true;
                    parent[uy * w + ux] = Some((cx, cy, act));
                    q.push_back((ux, uy));
                }
            }
        }
    }
    false
}

#[test]
fn gather_wood_and_wood_pickaxe_reachability_and_solved_rules() {
    let mut env = CrafterEnv::new(CrafterConfig::new(CrafterTask::GatherWood, 42));
    assert!(env.has_reachable_requirements());
    assert!(!env.is_task_solved());
    assert_eq!(env.snapshot().task_progress_pct, 0);
    assert!(gather_tree(&mut env));
    assert!(!env.is_task_solved());
    assert_eq!(env.snapshot().task_progress_pct, 45);
    assert!(gather_tree(&mut env));
    assert!(env.is_task_solved());
    assert_eq!(env.snapshot().task_progress_pct, 100);

    let mut env_wp = CrafterEnv::new(CrafterConfig::new(CrafterTask::WoodPickaxe, 42));
    assert!(env_wp.has_reachable_requirements());
    assert!(!env_wp.is_task_solved());
    for _ in 0..3 {
        assert!(gather_tree(&mut env_wp));
    }
    assert!(!env_wp.is_task_solved());
    assert!(
        env_wp.step(CrafterAction::PlaceTable).action_succeeded
            || DIRS.iter().any(|&(_, _, a)| {
                let _ = env_wp.step(a);
                env_wp.step(CrafterAction::PlaceTable).action_succeeded
            })
    );
    assert!(!env_wp.is_task_solved());
    assert!(env_wp.step(CrafterAction::MakeWoodPickaxe).action_succeeded);
    assert!(env_wp.is_task_solved());
    assert_eq!(env_wp.snapshot().task_progress_pct, 100);
}

#[test]
fn hidden_ce_refutes_without_appending_counterexample_to_history() {
    let mut env = ZendoEnv::new(ZendoConfig::hidden_ce(77, ZendoRuleFamily::Conjunctive, 32));
    let truth = env.ground_truth();
    let initial_len = env.snapshot().history.len();
    let wrong = env
        .consistent_rules()
        .into_iter()
        .find(|&r| r != truth)
        .expect("wrong consistent rule");

    let verdict = env.submit_hypothesis(wrong);
    match verdict {
        HypothesisVerdict::Refuted { violations, .. } => {
            assert!(
                violations
                    .iter()
                    .any(|v| matches!(v, ZendoViolation::HiddenCounterexample)),
                "expected HiddenCounterexample violation, got {violations:?}"
            );
        }
        HypothesisVerdict::Accepted => panic!("wrong rule must be refuted"),
    }
    assert_eq!(
        env.snapshot().history.len(),
        initial_len,
        "hidden_ce mode must never append free counterexamples to history"
    );
    assert_eq!(env.submit_hypothesis(truth), HypothesisVerdict::Accepted);
    assert!(env.snapshot().solved);
}

#[test]
fn default_zendo_config_preserves_counterexample_feedback() {
    let mut env = ZendoEnv::new(ZendoConfig {
        seed: 77,
        family: ZendoRuleFamily::Conjunctive,
        max_steps: 32,
        ..ZendoConfig::default()
    });
    let truth = env.ground_truth();
    let initial_len = env.snapshot().history.len();
    let wrong = env
        .consistent_rules()
        .into_iter()
        .find(|&r| r != truth)
        .expect("wrong consistent rule");
    let _ = env.submit_hypothesis(wrong);
    assert_eq!(env.snapshot().history.len(), initial_len + 1);
}
