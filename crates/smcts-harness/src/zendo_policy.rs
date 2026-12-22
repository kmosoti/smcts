use crate::schemas::pick_splitting_koan;
use smcts_core::types::ActionId;
use smcts_jepa::{ACTION_DIM, splitmix64};
use smcts_verifier::{
    HypothesisVerdict, Koan, Piece, ZColor, ZOrientation, ZShape, ZSize, ZendoEnv, ZendoRule,
};

pub const ZENDO_RULE_ACTION_BASE: u16 = 30;
pub const ZENDO_EXP_KOAN_ACTION_BASE: u16 = 2;
pub const ZENDO_EXP_KOAN_SLOTS: usize = 25;

/// Synthesizes a deterministic, oracle-free Zendo `Koan` experiment from slot index `0..25`.
/// Never inspects `consistent` rules or the environment's hidden ground truth.
#[must_use]
pub fn synthesize_experiment_koan(slot: usize) -> Koan {
    let s = slot % ZENDO_EXP_KOAN_SLOTS;
    let count = (s % 3) + 1;
    let mut st = splitmix64((s as u64).wrapping_add(0x5EED_C0AA_1234));
    let mut pieces = Vec::with_capacity(count);
    for k in 0..count {
        st = splitmix64(st);
        let color = ZColor::ALL[(s + k) % ZColor::ALL.len()];
        let size = ZSize::ALL[(s / 3 + k) % ZSize::ALL.len()];
        let shape = ZShape::ALL[((st >> 8) as usize) % ZShape::ALL.len()];
        let orientation = ZOrientation::ALL[((st >> 16) as usize) % ZOrientation::ALL.len()];
        let grounded = ((s + k + ((st >> 24) as usize)) & 1) == 0;
        pieces.push(Piece {
            color,
            size,
            shape,
            orientation,
            grounded,
        });
    }
    Koan { pieces }
}

/// Decodes the next Zendo step across all 66 rules with zero oracle leakage outside `ORACLE`.
/// Maps `(a0 * 17 + a1)` in `0..264` uniformly (exact 4 slots per rule at `ActionId(30 + ri)`);
/// slots `264..289` run oracle-free physical `Koan` experiments at `ActionId(2..27)`.
pub fn select_zendo_step(
    env: &mut ZendoEnv,
    all_rules: &[ZendoRule],
    consistent: &[ZendoRule],
    cem_actions: &[usize],
    allow_oracle: bool,
    cell_blocked: bool,
    verifier_calls: &mut usize,
) -> (Vec<ActionId>, bool, bool, Option<usize>) {
    let a0 = cem_actions.first().copied().unwrap_or(0) % ACTION_DIM;
    let a1 = cem_actions.get(1).copied().unwrap_or(0) % ACTION_DIM;
    let joint = a0 * ACTION_DIM + a1;
    let slots_per_rule = (ACTION_DIM * ACTION_DIM) / all_rules.len().max(1);
    let max_uniform = slots_per_rule * all_rules.len();
    let rule_opt = (joint < max_uniform).then(|| joint / slots_per_rule.max(1));
    if allow_oracle {
        if consistent.len() > 1
            && let Some(koan) = pick_splitting_koan(consistent)
        {
            *verifier_calls += 1;
            let ok = env.test_koan(koan).is_ok();
            return (vec![ActionId(0)], ok, env.snapshot().solved, None);
        }
        let target = consistent[0];
        let ri = all_rules.iter().position(|r| r == &target).unwrap_or(0);
        *verifier_calls += 1;
        let v = env.submit_hypothesis(target);
        return (
            vec![ActionId(ZENDO_RULE_ACTION_BASE + ri as u16)],
            matches!(v, HypothesisVerdict::Accepted),
            env.snapshot().solved,
            None,
        );
    }
    let Some(rule_idx) = rule_opt else {
        let exp_slot = joint.saturating_sub(max_uniform) % ZENDO_EXP_KOAN_SLOTS;
        let aid = ActionId(ZENDO_EXP_KOAN_ACTION_BASE + exp_slot as u16);
        if cell_blocked {
            return (vec![aid], false, env.snapshot().solved, Some(0));
        }
        let koan = synthesize_experiment_koan(exp_slot);
        *verifier_calls += 1;
        let ok = env.test_koan(koan).is_ok();
        return (vec![aid], ok, env.snapshot().solved, None);
    };
    let aid = ActionId(ZENDO_RULE_ACTION_BASE + rule_idx as u16);
    if cell_blocked {
        return (vec![aid], false, env.snapshot().solved, Some(0));
    }
    *verifier_calls += 1;
    let v = env.submit_hypothesis(all_rules[rule_idx]);
    let ok = matches!(v, HypothesisVerdict::Accepted);
    (
        vec![aid],
        ok,
        env.snapshot().solved,
        if ok { None } else { Some(0) },
    )
}
