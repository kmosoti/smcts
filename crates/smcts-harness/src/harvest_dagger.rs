use crate::crafter_plan::{guided_segment_rotated, next_subgoal};
use crate::features_rich::{crafter_dense_progress, crafter_snapshot_to_rich_obs};
use crate::harvest_bin::{FLAG_FEASIBLE, FLAG_TERMINAL, RichTrajectoryRecord};
use crate::harvest_rich_crafter::{crafter_step_reward, probe_crafter_negatives};
use crate::harvest_rich_zendo::fill_mc_returns;
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_jepa::{CRAFTER_ACTION_COUNT, DOMAIN_CRAFTER, JepaCheckpoint};
use smcts_verifier::{CrafterAction, CrafterConfig, CrafterEnv, CrafterTask};

pub const DAGGER_TASKS: [CrafterTask; 3] = [
    CrafterTask::StonePickaxe,
    CrafterTask::IronPickaxe,
    CrafterTask::SurvivalHazard,
];

fn sample_policy_action(logits: &[f32], rng: &mut ChaCha8Rng) -> CrafterAction {
    let n = logits.len().min(CRAFTER_ACTION_COUNT);
    if n == 0 {
        return CrafterAction::Noop;
    }
    let mut max_l = f32::NEG_INFINITY;
    for &lv in &logits[..n] {
        if lv.is_finite() {
            max_l = max_l.max(lv);
        }
    }
    if !max_l.is_finite() {
        return CrafterAction::Noop;
    }
    let mut probs = [0.0f32; CRAFTER_ACTION_COUNT];
    let mut sum = 0.0f32;
    for (i, &lv) in logits.iter().enumerate().take(n) {
        if lv.is_finite() {
            let e = ((lv - max_l) / 0.85).clamp(-30.0, 0.0).exp();
            probs[i] = e;
            sum += e;
        }
    }
    if sum <= 1e-12 {
        return CrafterAction::Noop;
    }
    let u = ((rng.next_u64() >> 40) as f32) / 16_777_216.0;
    let mut acc = 0.0f32;
    let mut chosen = 0usize;
    for (i, &p) in probs.iter().enumerate().take(n) {
        acc += p / sum;
        if u <= acc {
            chosen = i;
            break;
        }
    }
    CrafterAction::from_index(chosen as u8).unwrap_or(CrafterAction::Noop)
}

/// Runs an on-policy DAgger recovery rollout using a trained checkpoint's CPU policy prior,
/// recording exact expert `teacher_action` labels at every state visited by the learner.
#[allow(clippy::too_many_arguments)]
pub fn harvest_crafter_dagger_episode(
    ckpt: &JepaCheckpoint,
    task: CrafterTask,
    seed: u64,
    episode_id: u64,
    max_steps: u16,
    contrastive_neg: bool,
    out: &mut Vec<RichTrajectoryRecord>,
) {
    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(max_steps));
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ (task as u64 + 31).wrapping_mul(0xD6E8_FEB8_6659_FD93));
    let ep_start = out.len();
    let mut probes = Vec::new();
    for step in 0..max_steps {
        let snap_before = env.snapshot();
        if !snap_before.alive || snap_before.solved {
            break;
        }
        let obs = crafter_snapshot_to_rich_obs(&snap_before);
        let prev_prog = crafter_dense_progress(&snap_before);
        let rot = (seed as usize).wrapping_add(usize::from(step)) & 3;
        let subgoal = next_subgoal(&snap_before);
        let teacher = guided_segment_rotated(&env, subgoal, rot)
            .first()
            .copied()
            .unwrap_or(CrafterAction::Noop);
        let roll = rng.next_u64() % 100;
        let action = if roll < 75 {
            let z = ckpt.encode_cpu_slice(&obs, DOMAIN_CRAFTER);
            ckpt.predict_policy_cpu(&z, DOMAIN_CRAFTER)
                .map_or(teacher, |logits| sample_policy_action(&logits, &mut rng))
        } else {
            teacher
        };
        if contrastive_neg && step % 4 == 0 {
            probe_crafter_negatives(
                &env,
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
