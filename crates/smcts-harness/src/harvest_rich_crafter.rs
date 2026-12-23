use crate::crafter_path::DIRS;
use crate::crafter_plan::{guided_segment_rotated, next_subgoal};
use crate::features_rich::{crafter_dense_progress, crafter_snapshot_to_rich_obs};
use crate::harvest_bin::{FLAG_CONTRASTIVE, FLAG_FEASIBLE, FLAG_TERMINAL, RichTrajectoryRecord};
use crate::harvest_rich_zendo::fill_mc_returns;
use crate::schemas::CrafterSubgoal;
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_jepa::{DOMAIN_CRAFTER, RICH_OBS_INPUT_DIM};
use smcts_verifier::{CrafterAction, CrafterConfig, CrafterEnv, CrafterTask};

#[allow(clippy::too_many_arguments)]
pub(crate) fn probe_crafter_negatives(
    env: &CrafterEnv,
    obs: &[f32; RICH_OBS_INPUT_DIM],
    prev_prog: f32,
    episode_id: u64,
    seed: u64,
    teacher_action: u16,
    rot: usize,
    out: &mut Vec<RichTrajectoryRecord>,
) {
    let snap = env.snapshot();
    let (w, h) = (isize::from(snap.width), isize::from(snap.height));
    let (px, py) = (isize::from(snap.player_x), isize::from(snap.player_y));
    for k in 0..4 {
        let (dx, dy, mv) = DIRS[(rot + k) & 3];
        let (nx, ny) = (px + dx, py + dy);
        let blocked = nx < 0
            || ny < 0
            || nx >= w
            || ny >= h
            || !env.tile_at(nx as u8, ny as u8).is_walkable();
        if blocked {
            let mut probe = env.clone();
            let o = probe.step(mv);
            if o.primary_violation.is_some() {
                let s_after = probe.snapshot();
                out.push(RichTrajectoryRecord {
                    episode_id,
                    seed,
                    step: u16::MAX,
                    action: mv.as_index() as u16,
                    teacher_action,
                    domain_id: DOMAIN_CRAFTER,
                    flags: FLAG_CONTRASTIVE,
                    reward: -0.35,
                    progress: prev_prog,
                    delta_progress: 0.0,
                    mc_return: -0.35,
                    next_mc_return: 0.0,
                    obs: *obs,
                    next_obs: crafter_snapshot_to_rich_obs(&s_after),
                });
                break;
            }
        }
    }
    const CRAFTS: [CrafterAction; 7] = [
        CrafterAction::Do,
        CrafterAction::PlaceTable,
        CrafterAction::MakeWoodPickaxe,
        CrafterAction::MakeStonePickaxe,
        CrafterAction::PlaceFurnace,
        CrafterAction::MakeIronPickaxe,
        CrafterAction::MakeWoodSword,
    ];
    for k in 0..CRAFTS.len() {
        let act = CRAFTS[(rot + k) % CRAFTS.len()];
        let mut probe = env.clone();
        let o = probe.step(act);
        if o.primary_violation.is_some() {
            let s_after = probe.snapshot();
            out.push(RichTrajectoryRecord {
                episode_id,
                seed,
                step: u16::MAX,
                action: act.as_index() as u16,
                teacher_action,
                domain_id: DOMAIN_CRAFTER,
                flags: FLAG_CONTRASTIVE,
                reward: -0.35,
                progress: prev_prog,
                delta_progress: 0.0,
                mc_return: -0.35,
                next_mc_return: 0.0,
                obs: *obs,
                next_obs: crafter_snapshot_to_rich_obs(&s_after),
            });
            break;
        }
    }
}

#[must_use]
pub(crate) fn crafter_step_reward(
    action: CrafterAction,
    solved: bool,
    alive: bool,
    action_succeeded: bool,
    feasible: bool,
    delta_progress: f32,
) -> f32 {
    let is_idle = matches!(action, CrafterAction::Noop | CrafterAction::Sleep);
    if solved {
        1.0
    } else if !alive {
        -1.0
    } else if !feasible {
        -0.30
    } else if is_idle {
        -0.02
    } else {
        (delta_progress * 2.5 + if action_succeeded { 0.02 } else { -0.02 }).clamp(-1.0, 1.0)
    }
}

#[allow(clippy::too_many_arguments)]
fn record_crafter_rich(
    env: &mut CrafterEnv,
    episode_id: u64,
    seed: u64,
    start_step: u16,
    max_steps: u16,
    guided_pct: u64,
    contrastive_neg: bool,
    rng: &mut ChaCha8Rng,
    out: &mut Vec<RichTrajectoryRecord>,
) {
    let ep_start = out.len();
    let mut probes = Vec::new();
    for step in start_step..max_steps {
        let snap_before = env.snapshot();
        if !snap_before.alive || snap_before.solved {
            break;
        }
        let obs = crafter_snapshot_to_rich_obs(&snap_before);
        let prev_prog = crafter_dense_progress(&snap_before);
        let rot = (seed as usize).wrapping_add(usize::from(step)) & 3;
        let subgoal = next_subgoal(&snap_before);
        let teacher = guided_segment_rotated(env, subgoal, rot)
            .first()
            .copied()
            .unwrap_or(CrafterAction::Noop);
        let action = if (rng.next_u64() % 100) < guided_pct {
            teacher
        } else {
            CrafterAction::ALL[(rng.next_u64() as usize) % CrafterAction::ALL.len()]
        };
        if contrastive_neg && step % 3 == 0 {
            probe_crafter_negatives(
                env,
                &obs,
                prev_prog,
                episode_id,
                seed,
                teacher.as_index() as u16,
                rot,
                &mut probes,
            );
        }
        let outcome = env.step(action);
        let snap_after = env.snapshot();
        let next_obs = crafter_snapshot_to_rich_obs(&snap_after);
        let progress = crafter_dense_progress(&snap_after);
        let delta_progress = progress - prev_prog;
        let feasible = outcome.primary_violation.is_none();
        let terminal = outcome.solved || !outcome.alive || step + 1 >= max_steps;
        let reward = crafter_step_reward(
            action,
            outcome.solved,
            outcome.alive,
            outcome.action_succeeded,
            feasible,
            delta_progress,
        );
        let mut flags = 0u8;
        if feasible {
            flags |= FLAG_FEASIBLE;
        }
        if terminal {
            flags |= FLAG_TERMINAL;
        }
        out.push(RichTrajectoryRecord {
            episode_id,
            seed,
            step,
            action: action.as_index() as u16,
            teacher_action: teacher.as_index() as u16,
            domain_id: DOMAIN_CRAFTER,
            flags,
            reward,
            progress,
            delta_progress,
            mc_return: 0.0,
            next_mc_return: 0.0,
            obs,
            next_obs,
        });
        if terminal {
            break;
        }
    }
    fill_mc_returns(&mut out[ep_start..]);
    out.extend(probes);
}

pub fn harvest_crafter_rich_episode(
    task: CrafterTask,
    seed: u64,
    episode_id: u64,
    max_steps: u16,
    contrastive_neg: bool,
    out: &mut Vec<RichTrajectoryRecord>,
) {
    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(max_steps));
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ (task as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    record_crafter_rich(
        &mut env,
        episode_id,
        seed,
        0,
        max_steps,
        72,
        contrastive_neg,
        &mut rng,
        out,
    );
}

pub fn harvest_crafter_rich_curriculum(
    task: CrafterTask,
    seed: u64,
    episode_id: u64,
    max_steps: u16,
    stage: usize,
    contrastive_neg: bool,
    out: &mut Vec<RichTrajectoryRecord>,
) {
    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(max_steps));
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ (stage as u64 + 17).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    let st_mod = stage % 10;
    let target_ok = |s: &smcts_verifier::CrafterSnapshot| {
        if task == CrafterTask::SurvivalHazard {
            return if st_mod < 5 {
                s.tables_placed >= 1
            } else {
                s.inventory.wood_sword >= 1 || s.inventory.stone_sword >= 1
            };
        }
        match st_mod {
            0 => s.inventory.wood >= 2,
            1 => s.tables_placed >= 1,
            2 => s.inventory.wood_pickaxe >= 1,
            3 => s.inventory.stone >= 1,
            4 => s.inventory.stone >= 4,
            5 => s.inventory.coal >= 1,
            6 => s.inventory.stone_pickaxe >= 1,
            7 => s.inventory.iron >= 1,
            8 => s.inventory.iron >= 1 && s.inventory.stone >= 4 && s.furnaces_placed == 0,
            _ => s.furnaces_placed >= 1 && s.inventory.iron >= 1 && s.inventory.coal >= 1,
        }
    };
    let mut used = 0u16;
    let cap = (max_steps * 3 / 4).max(32);
    while used < cap && env.snapshot().alive && !env.snapshot().solved {
        let snap = env.snapshot();
        if target_ok(&snap) {
            break;
        }
        let rot = (seed as usize).wrapping_add(usize::from(used)) & 3;
        let sg = if task == CrafterTask::SurvivalHazard {
            next_subgoal(&snap)
        } else {
            match st_mod {
                0 => CrafterSubgoal::GatherWood(2),
                1 if snap.inventory.wood < 2 => CrafterSubgoal::GatherWood(2),
                1 => CrafterSubgoal::PlaceTable,
                _ => next_subgoal(&snap),
            }
        };
        let Some(&act) = guided_segment_rotated(&env, sg, rot).first() else {
            break;
        };
        let _ = env.step(act);
        used += 1;
    }
    let jitter = if st_mod >= 8 {
        1u16
    } else {
        1 + (rng.next_u64() % 3) as u16
    };
    for _ in 0..jitter {
        if !env.snapshot().alive || env.snapshot().solved || used >= max_steps {
            break;
        }
        let a = CrafterAction::ALL[(rng.next_u64() as usize) % CrafterAction::ALL.len()];
        let _ = env.step(a);
        used += 1;
    }
    let guided_pct = if st_mod >= 6 || task == CrafterTask::SurvivalHazard {
        86
    } else {
        72
    };
    record_crafter_rich(
        &mut env,
        episode_id,
        seed,
        used,
        max_steps,
        guided_pct,
        contrastive_neg,
        &mut rng,
        out,
    );
}
