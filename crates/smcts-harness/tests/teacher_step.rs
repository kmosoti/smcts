//! The teacher labels training data one step at a time, so followed one step at a time it must
//! finish the tasks. Its predecessor passed no such test and never placed a table.

use smcts_harness::crafter_plan::{next_subgoal, teacher_step};
use smcts_verifier::{CrafterAction, CrafterConfig, CrafterEnv, CrafterTask};

/// Episodes solved out of 200, and tables placed. `turning` varies the search order as harvest does.
fn follow(task: CrafterTask, turning: bool) -> (usize, usize) {
    let (mut solved, mut tables) = (0, 0);
    for seed in 1_830_000..1_830_200u64 {
        let mut env = CrafterEnv::new(CrafterConfig::new(task, seed));
        for step in 0..192usize {
            let snap = env.snapshot();
            if snap.solved || !snap.alive {
                break;
            }
            let rot = if turning {
                (seed as usize + step) & 3
            } else {
                0
            };
            let act = teacher_step(&env, next_subgoal(&snap), rot).expect("always has a move");
            tables += usize::from(act == CrafterAction::PlaceTable);
            env.step(act);
        }
        solved += usize::from(env.is_task_solved());
    }
    (solved, tables)
}

fn finishes(task: CrafterTask, least: usize) {
    for turning in [false, true] {
        let (solved, tables) = follow(task, turning);
        assert!(solved >= least, "{task:?}: {solved} of 200 solved");
        assert!(
            task == CrafterTask::GatherWood || tables >= 190,
            "{task:?}: {tables} tables"
        );
    }
}

#[test]
fn the_teacher_finishes_tasks_when_followed_step_by_step() {
    finishes(CrafterTask::GatherWood, 200);
    finishes(CrafterTask::WoodTable, 200);
    finishes(CrafterTask::WoodPickaxe, 200);
    finishes(CrafterTask::StonePickaxe, 200);
    finishes(CrafterTask::SurvivalHazard, 190);
}

#[test]
fn the_teacher_makes_room_for_the_furnace() {
    finishes(CrafterTask::IronPickaxe, 190);
}
