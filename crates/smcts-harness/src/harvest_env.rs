use crate::config::TaskKind;
use crate::crafter_plan::{guided_segment, next_subgoal};
use crate::features::crafter_snapshot_to_features;
use crate::features_zendo::encode_zendo_history;
use crate::harvest::{HARVEST_SCHEMA_VERSION, TrajectoryRecord};
use crate::schemas::CrafterSubgoal;
use crate::zendo_policy::{ZendoMove, synthesize_experiment_koan};
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_jepa::{DOMAIN_CRAFTER, DOMAIN_ZENDO, ZENDO_EXP_COUNT, encode_crafter};
use smcts_verifier::{
    CrafterAction, CrafterConfig, CrafterEnv, CrafterTask, HypothesisVerdict, ZendoConfig,
    ZendoEnv, ZendoRule, ZendoRuleFamily,
};

#[allow(clippy::too_many_arguments)]
fn record_crafter_rollout(
    env: &mut CrafterEnv,
    task_name: &str,
    episode_id: u64,
    seed: u64,
    start_step: u16,
    max_steps: u16,
    guided_pct: u64,
    rng: &mut ChaCha8Rng,
    out: &mut Vec<TrajectoryRecord>,
) {
    for step in start_step..max_steps {
        let snap_before = env.snapshot();
        if !snap_before.alive || snap_before.solved {
            break;
        }
        let obs_features = encode_crafter(&crafter_snapshot_to_features(&snap_before));
        let local_patch: Vec<u8> = snap_before.local_patch.iter().map(|t| *t as u8).collect();
        let prev_prog = f32::from(snap_before.task_progress_pct) / 100.0;

        let roll = rng.next_u64() % 100;
        let action = if roll < guided_pct {
            let subgoal = next_subgoal(&snap_before);
            guided_segment(env, subgoal)
                .first()
                .copied()
                .unwrap_or(CrafterAction::Noop)
        } else {
            CrafterAction::ALL[(rng.next_u64() as usize) % CrafterAction::ALL.len()]
        };

        let outcome = env.step(action);
        let snap_after = env.snapshot();
        let next_obs_features = encode_crafter(&crafter_snapshot_to_features(&snap_after));
        let next_local_patch: Vec<u8> = snap_after.local_patch.iter().map(|t| *t as u8).collect();
        let progress = f32::from(snap_after.task_progress_pct) / 100.0;
        let delta_progress = progress - prev_prog;
        let feasible = outcome.primary_violation.is_none();
        let terminal = outcome.solved || !outcome.alive || step + 1 >= max_steps;
        let reward = if outcome.solved {
            1.0
        } else if !outcome.alive {
            -1.0
        } else if !feasible {
            -0.25
        } else {
            (delta_progress * 2.0
                + if outcome.action_succeeded {
                    0.05
                } else {
                    -0.01
                })
            .clamp(-1.0, 1.0)
        };

        out.push(TrajectoryRecord {
            schema: HARVEST_SCHEMA_VERSION.to_string(),
            env: "crafter".to_string(),
            task: task_name.to_string(),
            episode_id,
            seed,
            step,
            obs_features,
            local_patch,
            action: action.as_index(),
            next_obs_features,
            next_local_patch,
            reward,
            progress,
            delta_progress,
            feasible,
            terminal,
            domain_id: DOMAIN_CRAFTER,
            rule_index: None,
        });
        if terminal {
            break;
        }
    }
}

pub fn harvest_crafter_episode(
    task: CrafterTask,
    seed: u64,
    episode_id: u64,
    max_steps: u16,
    out: &mut Vec<TrajectoryRecord>,
) {
    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(max_steps));
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ (task as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let task_name = TaskKind::Crafter(task).as_str();
    record_crafter_rollout(
        &mut env, task_name, episode_id, seed, 0, max_steps, 70, &mut rng, out,
    );
}

/// Fast-forwards a Crafter episode to a varied prerequisite milestone state before recording
/// novel crafting transitions (`--curriculum-prefixes`, zero episode cloning).
pub fn harvest_crafter_curriculum_episode(
    task: CrafterTask,
    seed: u64,
    episode_id: u64,
    max_steps: u16,
    prefix_stage: usize,
    out: &mut Vec<TrajectoryRecord>,
) {
    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(max_steps));
    let mut rng = ChaCha8Rng::seed_from_u64(
        seed ^ (prefix_stage as u64 + 11).wrapping_mul(0xBF58_476D_1CE4_E5B9),
    );
    let target_ok = |s: &smcts_verifier::CrafterSnapshot| match prefix_stage % 5 {
        0 => s.inventory.wood >= 2,
        1 => s.tables_placed >= 1,
        2 => s.inventory.wood_pickaxe >= 1,
        3 => s.inventory.stone >= 1 && s.inventory.stone_pickaxe == 0,
        _ => s.furnaces_placed >= 1 || s.inventory.stone_pickaxe >= 1,
    };
    let mut steps_used = 0u16;
    let prefix_cap = (max_steps / 2).max(16);
    while steps_used < prefix_cap && env.snapshot().alive && !env.snapshot().solved {
        let snap = env.snapshot();
        if target_ok(&snap) {
            break;
        }
        let sg = match prefix_stage % 5 {
            0 => CrafterSubgoal::GatherWood(2),
            1 if snap.inventory.wood < 2 => CrafterSubgoal::GatherWood(2),
            1 => CrafterSubgoal::PlaceTable,
            _ => next_subgoal(&snap),
        };
        let seg = guided_segment(&env, sg);
        let Some(&act) = seg.first() else {
            break;
        };
        let _ = env.step(act);
        steps_used += 1;
    }
    // Jitter position with 2..4 random actions so prefix starts are genuinely diverse.
    let jitter = 2 + (rng.next_u64() % 3) as u16;
    for _ in 0..jitter {
        if !env.snapshot().alive || env.snapshot().solved || steps_used >= max_steps {
            break;
        }
        let a = CrafterAction::ALL[(rng.next_u64() as usize) % CrafterAction::ALL.len()];
        let _ = env.step(a);
        steps_used += 1;
    }
    let task_name = TaskKind::Crafter(task).as_str();
    record_crafter_rollout(
        &mut env, task_name, episode_id, seed, steps_used, max_steps, 50, &mut rng, out,
    );
}

/// Harvests a hidden-counterexample Zendo episode using the exact unified `91`-move catalog
/// (`0..25` deterministic koan probes, `25..91` rule submissions) and pure history features.
pub fn harvest_zendo_episode(
    family: ZendoRuleFamily,
    seed: u64,
    episode_id: u64,
    max_steps: u16,
    out: &mut Vec<TrajectoryRecord>,
) {
    let z_cap = max_steps.min(32);
    let mut env = ZendoEnv::new(ZendoConfig::hidden_ce(seed, family, z_cap));
    let all_rules = ZendoRule::all_rules();
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ (family as u64 + 7).wrapping_mul(0x517c_c1b7_2722_0a95));
    let task_name = TaskKind::Zendo(family).as_str();
    let ln_total = (all_rules.len().max(2) as f32).ln();

    for step in 0..z_cap {
        let snap_before = env.snapshot();
        if snap_before.solved {
            break;
        }
        let obs_features = encode_zendo_history(&snap_before);
        let cons_before = env.consistent_rules();
        let prev_n = cons_before.len().max(1) as f32;
        let prev_prog = (1.0 - (prev_n.ln() / ln_total)).clamp(0.0, 0.99);

        let roll = rng.next_u64() % 100;
        let (mv, rule_idx_opt, feasible, solved) = if cons_before.len() == 1 && roll < 80 {
            let ri = all_rules
                .iter()
                .position(|r| r == &cons_before[0])
                .unwrap_or(0);
            let v = env.submit_hypothesis(all_rules[ri]);
            (
                ZendoMove::SubmitRule(ri as u8),
                Some(ri),
                matches!(v, HypothesisVerdict::Accepted),
                env.snapshot().solved,
            )
        } else if roll < 65 {
            // Choose the deterministic probe slot in `0..25` that best splits `cons_before`
            // (teacher action for harvest only; never leaked at eval time).
            let slot = (0..ZENDO_EXP_COUNT)
                .max_by_key(|&s| {
                    let k = synthesize_experiment_koan(s);
                    let pos = cons_before.iter().filter(|r| r.matches(&k)).count();
                    pos.min(cons_before.len().saturating_sub(pos))
                })
                .unwrap_or((rng.next_u64() as usize) % ZENDO_EXP_COUNT);
            let koan = synthesize_experiment_koan(slot);
            let ok = env.test_koan(koan).is_ok();
            (ZendoMove::TestKoan(slot as u8), None, ok, false)
        } else {
            let r_idx = (rng.next_u64() as usize) % all_rules.len();
            let v = env.submit_hypothesis(all_rules[r_idx]);
            let ok = matches!(v, HypothesisVerdict::Accepted);
            (
                ZendoMove::SubmitRule(r_idx as u8),
                Some(r_idx),
                ok,
                env.snapshot().solved,
            )
        };

        let snap_after = env.snapshot();
        let cons_after = env.consistent_rules();
        let next_obs_features = encode_zendo_history(&snap_after);
        let next_n = cons_after.len().max(1) as f32;
        let progress = if solved {
            1.0
        } else {
            (1.0 - (next_n.ln() / ln_total)).clamp(0.0, 0.99)
        };
        let delta_progress = progress - prev_prog;
        let terminal = solved || step + 1 >= z_cap;
        let reward = if solved {
            1.0
        } else if !feasible {
            -0.30
        } else {
            ((prev_n - next_n) / prev_n).clamp(0.0, 0.5)
        };

        out.push(TrajectoryRecord {
            schema: HARVEST_SCHEMA_VERSION.to_string(),
            env: "zendo".to_string(),
            task: task_name.to_string(),
            episode_id,
            seed,
            step,
            obs_features,
            local_patch: Vec::new(),
            action: mv.to_move_id(),
            next_obs_features,
            next_local_patch: Vec::new(),
            reward,
            progress,
            delta_progress,
            feasible,
            terminal,
            domain_id: DOMAIN_ZENDO,
            rule_index: rule_idx_opt,
        });
        if terminal {
            break;
        }
    }
}
