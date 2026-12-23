use crate::features_rich::zendo_history_to_rich_obs;
use crate::harvest_bin::{FLAG_CONTRASTIVE, FLAG_FEASIBLE, FLAG_TERMINAL, RichTrajectoryRecord};
use crate::zendo_policy::{ZendoMove, synthesize_experiment_koan};
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_jepa::{DOMAIN_ZENDO, ZENDO_EXP_COUNT};
use smcts_verifier::{HypothesisVerdict, ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily};

pub const MC_GAMMA: f32 = 0.96;

pub fn fill_mc_returns(slice: &mut [RichTrajectoryRecord]) {
    let mut g_next = 0.0f32;
    for rec in slice.iter_mut().rev() {
        let g = rec.reward + MC_GAMMA * g_next;
        rec.mc_return = g;
        rec.next_mc_return = g_next;
        g_next = if rec.is_terminal() { 0.0 } else { g };
    }
}

pub fn harvest_zendo_rich_episode(
    family: ZendoRuleFamily,
    seed: u64,
    episode_id: u64,
    max_steps: u16,
    contrastive_neg: bool,
    out: &mut Vec<RichTrajectoryRecord>,
) {
    let z_cap = max_steps.min(32);
    let mut env = ZendoEnv::new(ZendoConfig::hidden_ce(seed, family, z_cap));
    let all_rules = ZendoRule::all_rules();
    let mut rng =
        ChaCha8Rng::seed_from_u64(seed ^ (family as u64 + 7).wrapping_mul(0x517c_c1b7_2722_0a95));
    let ln_total = (all_rules.len().max(2) as f32).ln();
    let ep_start = out.len();
    let mut probes = Vec::new();
    for step in 0..z_cap {
        let snap_before = env.snapshot();
        if snap_before.solved {
            break;
        }
        let obs = zendo_history_to_rich_obs(&snap_before);
        let cons_before = env.consistent_rules();
        let prev_n = cons_before.len().max(1) as f32;
        let prev_prog = (1.0 - (prev_n.ln() / ln_total)).clamp(0.0, 0.99);
        let best_koan = (0..ZENDO_EXP_COUNT)
            .max_by_key(|&s| {
                let k = synthesize_experiment_koan(s);
                let pos = cons_before.iter().filter(|r| r.matches(&k)).count();
                pos.min(cons_before.len().saturating_sub(pos))
            })
            .unwrap_or(0);
        let teacher_mv = if cons_before.len() == 1 {
            let ri = all_rules
                .iter()
                .position(|r| r == &cons_before[0])
                .unwrap_or(0);
            ZendoMove::SubmitRule(ri as u8)
        } else {
            ZendoMove::TestKoan(best_koan as u8)
        };
        if contrastive_neg && cons_before.len() <= 8 {
            let bad_ri = (rng.next_u64() as usize) % all_rules.len();
            let mut probe = env.clone();
            let v = probe.submit_hypothesis(all_rules[bad_ri]);
            let ok = matches!(v, HypothesisVerdict::Accepted);
            let s_after = probe.snapshot();
            probes.push(RichTrajectoryRecord {
                episode_id,
                seed,
                step: u16::MAX,
                action: ZendoMove::SubmitRule(bad_ri as u8).to_move_id() as u16,
                teacher_action: teacher_mv.to_move_id() as u16,
                domain_id: DOMAIN_ZENDO,
                flags: FLAG_CONTRASTIVE | if ok { FLAG_FEASIBLE } else { 0 },
                reward: if ok { 1.0 } else { -0.35 },
                progress: if ok { 1.0 } else { prev_prog },
                delta_progress: if ok { 1.0 - prev_prog } else { 0.0 },
                mc_return: if ok { 1.0 } else { -0.35 },
                next_mc_return: 0.0,
                obs,
                next_obs: zendo_history_to_rich_obs(&s_after),
            });
        }
        let roll = rng.next_u64() % 100;
        let (mv, feasible, solved) = if cons_before.len() == 1 && roll < 82 {
            let ZendoMove::SubmitRule(ri) = teacher_mv else {
                unreachable!()
            };
            let v = env.submit_hypothesis(all_rules[usize::from(ri)]);
            (
                teacher_mv,
                matches!(v, HypothesisVerdict::Accepted),
                env.snapshot().solved,
            )
        } else if roll < 70 {
            let slot = if roll < 58 {
                best_koan
            } else {
                (rng.next_u64() as usize) % ZENDO_EXP_COUNT
            };
            let ok = env.test_koan(synthesize_experiment_koan(slot)).is_ok();
            (ZendoMove::TestKoan(slot as u8), ok, false)
        } else {
            let ri = (rng.next_u64() as usize) % all_rules.len();
            let v = env.submit_hypothesis(all_rules[ri]);
            (
                ZendoMove::SubmitRule(ri as u8),
                matches!(v, HypothesisVerdict::Accepted),
                env.snapshot().solved,
            )
        };
        let snap_after = env.snapshot();
        let next_n = env.consistent_rules().len().max(1) as f32;
        let progress = if solved {
            1.0
        } else {
            (1.0 - (next_n.ln() / ln_total)).clamp(0.0, 0.99)
        };
        let terminal = solved || step + 1 >= z_cap;
        let reward = if solved {
            1.0
        } else if !feasible {
            -0.35
        } else {
            ((prev_n - next_n) / prev_n).clamp(0.0, 0.5)
        };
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
            action: mv.to_move_id() as u16,
            teacher_action: teacher_mv.to_move_id() as u16,
            domain_id: DOMAIN_ZENDO,
            flags,
            reward,
            progress,
            delta_progress: progress - prev_prog,
            mc_return: 0.0,
            next_mc_return: 0.0,
            obs,
            next_obs: zendo_history_to_rich_obs(&snap_after),
        });
        if terminal {
            break;
        }
    }
    fill_mc_returns(&mut out[ep_start..]);
    out.extend(probes);
}
