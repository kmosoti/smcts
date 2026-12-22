use crate::config::TaskKind;
use crate::crafter_plan::{guided_segment, next_subgoal};
use crate::features::{crafter_snapshot_to_features, zendo_snapshot_to_features};
use crate::harvest::{HARVEST_SCHEMA_VERSION, TrajectoryRecord};
use crate::schemas::pick_splitting_koan;
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_jepa::{encode_crafter, encode_zendo};
use smcts_verifier::{
    CrafterAction, CrafterConfig, CrafterEnv, CrafterTask, HypothesisVerdict, ZendoConfig,
    ZendoEnv, ZendoRule, ZendoRuleFamily,
};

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

    for step in 0..max_steps {
        let snap_before = env.snapshot();
        if !snap_before.alive || snap_before.solved {
            break;
        }
        let obs_features = encode_crafter(&crafter_snapshot_to_features(&snap_before));
        let local_patch: Vec<u8> = snap_before.local_patch.iter().map(|t| *t as u8).collect();
        let prev_prog = f32::from(snap_before.task_progress_pct) / 100.0;

        let roll = rng.next_u64() % 100;
        let action = if roll < 70 {
            let subgoal = next_subgoal(&snap_before);
            guided_segment(&env, subgoal)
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
        let feasible = outcome.primary_violation.is_none();
        let terminal = outcome.solved || !outcome.alive || step + 1 >= max_steps;
        let reward = if outcome.solved {
            1.0
        } else if !outcome.alive {
            -1.0
        } else if !feasible {
            -0.25
        } else {
            ((progress - prev_prog) * 2.0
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
            feasible,
            terminal,
            domain_id: 0,
            rule_index: None,
        });
        if terminal {
            break;
        }
    }
}

pub fn harvest_zendo_episode(
    family: ZendoRuleFamily,
    seed: u64,
    episode_id: u64,
    max_steps: u16,
    out: &mut Vec<TrajectoryRecord>,
) {
    let z_cap = max_steps.min(32);
    let mut env = ZendoEnv::new(ZendoConfig {
        seed,
        family,
        max_steps: z_cap,
    });
    let all_rules = ZendoRule::all_rules();
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ (family as u64 + 7).wrapping_mul(0x517c_c1b7_2722_0a95));
    let task_name = TaskKind::Zendo(family).as_str();

    for step in 0..z_cap {
        let snap_before = env.snapshot();
        if snap_before.solved {
            break;
        }
        let cons_before = env.consistent_rules();
        let obs_features = encode_zendo(&zendo_snapshot_to_features(&snap_before, &cons_before));
        let prev_n = cons_before.len().max(1) as f32;

        let roll = rng.next_u64() % 100;
        let (action_idx, rule_idx_opt, feasible, solved) = if cons_before.len() == 1 && roll < 80 {
            let ri = all_rules.iter().position(|r| r == &cons_before[0]);
            let v = env.submit_hypothesis(cons_before[0]);
            (
                1usize,
                ri,
                matches!(v, HypothesisVerdict::Accepted),
                env.snapshot().solved,
            )
        } else if roll < 65
            && let Some(koan) = pick_splitting_koan(&cons_before)
        {
            let ok = env.test_koan(koan).is_ok();
            (0usize, None, ok, env.snapshot().solved)
        } else {
            let r_idx = (rng.next_u64() as usize) % all_rules.len();
            let v = env.submit_hypothesis(all_rules[r_idx]);
            let ok = matches!(v, HypothesisVerdict::Accepted);
            (2 + (r_idx % 15), Some(r_idx), ok, env.snapshot().solved)
        };

        let snap_after = env.snapshot();
        let cons_after = env.consistent_rules();
        let next_obs_features = encode_zendo(&zendo_snapshot_to_features(&snap_after, &cons_after));
        let next_n = cons_after.len().max(1) as f32;
        let progress = if solved {
            1.0
        } else {
            (1.0 - (next_n.ln() / (all_rules.len().max(2) as f32).ln())).clamp(0.0, 0.99)
        };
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
            action: action_idx,
            next_obs_features,
            next_local_patch: Vec::new(),
            reward,
            progress,
            feasible,
            terminal,
            domain_id: 1,
            rule_index: rule_idx_opt,
        });
        if terminal {
            break;
        }
    }
}
