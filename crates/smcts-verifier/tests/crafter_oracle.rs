use proptest::prelude::*;
use smcts_verifier::{
    CrafterAction, CrafterConfig, CrafterEnv, CrafterTask, CrafterViolation, Tile,
};
use std::collections::{BTreeSet, VecDeque};
use std::mem::size_of;
use std::time::Instant;

const DIRS: [(isize, isize, CrafterAction); 4] = [
    (-1, 0, CrafterAction::MoveLeft),
    (1, 0, CrafterAction::MoveRight),
    (0, -1, CrafterAction::MoveUp),
    (0, 1, CrafterAction::MoveDown),
];

fn bfs_path_where<F>(env: &CrafterEnv, stop_pred: F) -> Option<Vec<CrafterAction>>
where
    F: Fn(&CrafterEnv, usize, usize) -> bool,
{
    let snap = env.snapshot();
    let (w, h) = (snap.width as usize, snap.height as usize);
    let start = (snap.player_x as usize, snap.player_y as usize);
    let mut visited = vec![false; w * h];
    let mut parent: Vec<Option<(usize, usize, CrafterAction)>> = vec![None; w * h];
    let mut queue = VecDeque::new();
    visited[start.1 * w + start.0] = true;
    queue.push_back(start);

    while let Some((cx, cy)) = queue.pop_front() {
        if stop_pred(env, cx, cy) {
            let mut path = Vec::new();
            let mut cur = (cx, cy);
            while let Some((px, py, act)) = parent[cur.1 * w + cur.0] {
                path.push(act);
                cur = (px, py);
            }
            path.reverse();
            return Some(path);
        }
        for &(dx, dy, act) in &DIRS {
            let (nx, ny) = (cx as isize + dx, cy as isize + dy);
            if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                let (ux, uy) = (nx as usize, ny as usize);
                if !visited[uy * w + ux] && env.tile_at(ux as u8, uy as u8).is_walkable() {
                    visited[uy * w + ux] = true;
                    parent[uy * w + ux] = Some((cx, cy, act));
                    queue.push_back((ux, uy));
                }
            }
        }
    }
    None
}

fn face_and_do(env: &mut CrafterEnv, target_pred: fn(Tile) -> bool) -> bool {
    let snap = env.snapshot();
    let (w, h) = (snap.width as isize, snap.height as isize);
    let Some(path) = bfs_path_where(env, |e, cx, cy| {
        DIRS.iter().any(|&(dx, dy, _)| {
            let (nx, ny) = (cx as isize + dx, cy as isize + dy);
            nx >= 0 && ny >= 0 && nx < w && ny < h && target_pred(e.tile_at(nx as u8, ny as u8))
        })
    }) else {
        return false;
    };
    for act in path {
        env.step(act);
    }
    let snap = env.snapshot();
    for (dx, dy, move_act) in DIRS {
        let (tx, ty) = (
            isize::from(snap.player_x) + dx,
            isize::from(snap.player_y) + dy,
        );
        if tx >= 0 && ty >= 0 && tx < w && ty < h && target_pred(env.tile_at(tx as u8, ty as u8)) {
            if !env.facing_matches(move_act) {
                env.step(move_act);
            }
            return env.step(CrafterAction::Do).action_succeeded;
        }
    }
    false
}

fn place_in_clearing(env: &mut CrafterEnv, place_act: CrafterAction, near_table: bool) -> bool {
    let snap = env.snapshot();
    let (w, h) = (snap.width as isize, snap.height as isize);
    let ok = |x: isize, y: isize| x >= 0 && y >= 0 && x < w && y < h;
    for min_open in [4usize, 3usize, 1usize] {
        for py in 0..h {
            for px in 0..w {
                if !env.tile_at(px as u8, py as u8).is_walkable() {
                    continue;
                }
                let open = DIRS
                    .iter()
                    .filter(|&&(dx, dy, _)| {
                        ok(px + dx, py + dy)
                            && env.tile_at((px + dx) as u8, (py + dy) as u8).is_walkable()
                    })
                    .count();
                if open < min_open
                    || (near_table
                        && !DIRS.iter().any(|&(dx, dy, _)| {
                            ok(px + dx, py + dy)
                                && env.tile_at((px + dx) as u8, (py + dy) as u8) == Tile::Table
                        }))
                {
                    continue;
                }
                for &(dx, dy, move_act) in &DIRS {
                    let (ax, ay, fx, fy) = (px - dx, py - dy, px + dx, py + dy);
                    if ok(ax, ay)
                        && ok(fx, fy)
                        && env.tile_at(ax as u8, ay as u8).is_walkable()
                        && env.tile_at(fx as u8, fy as u8).is_placeable()
                        && let Some(path) =
                            bfs_path_where(env, |_, cx, cy| (cx, cy) == (ax as usize, ay as usize))
                    {
                        for act in path {
                            env.step(act);
                        }
                        env.step(move_act);
                        return env.step(place_act).action_succeeded;
                    }
                }
            }
        }
    }
    false
}

#[test]
fn balrog_action_set_and_compact_state() {
    assert_eq!(CrafterAction::ALL.len(), 17);
    let mut names = BTreeSet::new();
    for (idx, &action) in CrafterAction::ALL.iter().enumerate() {
        assert_eq!(action.as_index(), idx);
        assert_eq!(CrafterAction::from_index(idx as u8), Some(action));
        assert!(names.insert(action.name()));
    }
    assert_eq!(CrafterAction::from_index(17), None);
    assert!(
        size_of::<CrafterEnv>() < 4096,
        "CrafterEnv must stay < 4 KiB, got {}",
        size_of::<CrafterEnv>()
    );
}

#[test]
fn deterministic_replay_across_seeds() {
    let actions = [
        CrafterAction::MoveRight,
        CrafterAction::Do,
        CrafterAction::MoveUp,
        CrafterAction::Do,
        CrafterAction::PlaceTable,
        CrafterAction::MakeWoodPickaxe,
        CrafterAction::Sleep,
        CrafterAction::Noop,
    ];
    for seed in [0_u64, 7, 42, 999] {
        let cfg = CrafterConfig::new(CrafterTask::WoodTable, seed);
        let mut a = CrafterEnv::new(cfg);
        let mut b = CrafterEnv::new(cfg);
        for &act in &actions {
            assert_eq!(a.step(act), b.step(act));
        }
        assert_eq!(a.snapshot(), b.snapshot());
    }
}

#[test]
fn verify_segment_emits_exact_violation_atoms() {
    let cfg = CrafterConfig::new(CrafterTask::IronPickaxe, 123);
    let env = CrafterEnv::new(cfg);

    let check_table = env.verify_segment(&[CrafterAction::MakeWoodPickaxe]);
    assert!(!check_table.ok);
    assert!(
        check_table
            .violation_atoms
            .contains(&CrafterViolation::MissingTable)
    );

    let check_furnace = env.verify_segment(&[CrafterAction::MakeIronPickaxe]);
    assert!(!check_furnace.ok);
    assert!(
        check_furnace
            .violation_atoms
            .contains(&CrafterViolation::MissingTable)
    );
    assert!(
        check_furnace
            .violation_atoms
            .contains(&CrafterViolation::MissingFurnace)
    );
    assert!(
        check_furnace
            .violation_atoms
            .contains(&CrafterViolation::LowResource)
    );

    let check_place = env.verify_segment(&[CrafterAction::PlaceTable]);
    assert!(!check_place.ok);
    assert!(
        check_place
            .violation_atoms
            .contains(&CrafterViolation::LowResource)
    );
}

#[test]
fn wood_table_and_stone_pickaxe_solvable_across_seeds() {
    for seed in 0..12_u64 {
        let mut env = CrafterEnv::new(CrafterConfig::new(CrafterTask::WoodTable, seed));
        for _ in 0..2 {
            assert!(
                face_and_do(&mut env, |t| t == Tile::Tree),
                "wood seed {seed}"
            );
        }
        assert!(place_in_clearing(
            &mut env,
            CrafterAction::PlaceTable,
            false
        ));
        assert!(env.is_task_solved(), "WoodTable solved on seed {seed}");

        let mut env_s = CrafterEnv::new(CrafterConfig::new(CrafterTask::StonePickaxe, seed));
        for _ in 0..4 {
            assert!(
                face_and_do(&mut env_s, |t| t == Tile::Tree),
                "tree seed {seed}"
            );
        }
        assert!(place_in_clearing(
            &mut env_s,
            CrafterAction::PlaceTable,
            false
        ));
        assert!(env_s.step(CrafterAction::MakeWoodPickaxe).action_succeeded);
        assert!(face_and_do(&mut env_s, |t| t == Tile::Stone));
        assert!(face_and_do(&mut env_s, |t| t == Tile::Table));
        assert!(env_s.step(CrafterAction::MakeStonePickaxe).action_succeeded);
        assert!(env_s.is_task_solved(), "StonePickaxe solved on seed {seed}");
    }
}

#[test]
fn iron_pickaxe_and_survival_hazard_solvable_across_seeds() {
    for seed in 0..12_u64 {
        let mut env = CrafterEnv::new(CrafterConfig::new(CrafterTask::IronPickaxe, seed));
        for _ in 0..5 {
            assert!(
                face_and_do(&mut env, |t| t == Tile::Tree),
                "iron wood {seed}"
            );
        }
        assert!(place_in_clearing(
            &mut env,
            CrafterAction::PlaceTable,
            false
        ));
        assert!(env.step(CrafterAction::MakeWoodPickaxe).action_succeeded);
        for _ in 0..5 {
            assert!(
                face_and_do(&mut env, |t| t == Tile::Stone),
                "iron stone {seed}"
            );
        }
        assert!(
            face_and_do(&mut env, |t| t == Tile::Coal),
            "iron coal {seed}"
        );
        assert!(face_and_do(&mut env, |t| t == Tile::Table));
        assert!(env.step(CrafterAction::MakeStonePickaxe).action_succeeded);
        assert!(
            face_and_do(&mut env, |t| t == Tile::Iron),
            "iron ore {seed}"
        );
        assert!(
            place_in_clearing(&mut env, CrafterAction::PlaceFurnace, true),
            "furnace seed {seed}"
        );
        assert!(env.step(CrafterAction::MakeIronPickaxe).action_succeeded);
        assert!(env.is_task_solved(), "IronPickaxe solved on seed {seed}");

        let mut env_h = CrafterEnv::new(CrafterConfig::new(CrafterTask::SurvivalHazard, seed));
        assert!(env_h.has_reachable_requirements());
        for _ in 0..3 {
            assert!(face_and_do(&mut env_h, |t| t == Tile::Tree));
        }
        assert!(place_in_clearing(
            &mut env_h,
            CrafterAction::PlaceTable,
            false
        ));
        assert!(env_h.step(CrafterAction::MakeWoodSword).action_succeeded);
        assert!(face_and_do(&mut env_h, |t| t == Tile::Zombie));
        assert!(
            env_h.is_task_solved(),
            "SurvivalHazard solved on seed {seed}"
        );
    }
}

#[test]
fn crafter_throughput_exceeds_50k_steps_per_sec() {
    let mut env = CrafterEnv::new(CrafterConfig::new(CrafterTask::StonePickaxe, 2026));
    let total_steps: usize = 100_000;
    let start = Instant::now();
    for i in 0..total_steps {
        let act = CrafterAction::ALL[i % CrafterAction::ALL.len()];
        let _ = env.step(act);
        if !env.snapshot().alive {
            env = CrafterEnv::new(CrafterConfig::new(CrafterTask::StonePickaxe, i as u64));
        }
    }
    let elapsed = start.elapsed().as_secs_f64();
    let steps_per_sec = total_steps as f64 / elapsed.max(1e-9);
    assert!(
        steps_per_sec >= 50_000.0,
        "expected >= 50k steps/s, got {steps_per_sec:.1} steps/s"
    );
}

proptest! {
    #[test]
    fn all_tasks_guarantee_reachable_requirements(
        seed in any::<u64>(),
        task_idx in 0..4usize,
    ) {
        let task = [
            CrafterTask::WoodTable,
            CrafterTask::StonePickaxe,
            CrafterTask::IronPickaxe,
            CrafterTask::SurvivalHazard,
        ][task_idx];
        let env = CrafterEnv::new(CrafterConfig::new(task, seed));
        prop_assert!(env.has_reachable_requirements());
    }
}
