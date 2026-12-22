use crate::schemas::pick_splitting_koan;
use smcts_core::types::ActionId;
use smcts_jepa::ACTION_DIM;
use smcts_verifier::{HypothesisVerdict, ZendoEnv, ZendoRule};

/// Decodes the next Zendo step across all 66 rules with zero oracle leakage outside `ORACLE`.
pub fn select_zendo_step(
    env: &mut ZendoEnv,
    all_rules: &[ZendoRule],
    consistent: &[ZendoRule],
    cem_actions: &[usize],
    allow_oracle: bool,
    cell_blocked: bool,
    verifier_calls: &mut usize,
) -> (Vec<ActionId>, bool, bool, Option<usize>) {
    let a0 = cem_actions.first().copied().unwrap_or(0);
    let a1 = cem_actions.get(1).copied().unwrap_or(0);
    let rule_idx = (a0 * ACTION_DIM + a1) % all_rules.len();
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
            vec![ActionId(10 + ri as u16)],
            matches!(v, HypothesisVerdict::Accepted),
            env.snapshot().solved,
            None,
        );
    }
    if cell_blocked {
        return (
            vec![ActionId(10 + rule_idx as u16)],
            false,
            env.snapshot().solved,
            Some(0),
        );
    }
    *verifier_calls += 1;
    let v = env.submit_hypothesis(all_rules[rule_idx]);
    let ok = matches!(v, HypothesisVerdict::Accepted);
    (
        vec![ActionId(10 + rule_idx as u16)],
        ok,
        env.snapshot().solved,
        if ok { None } else { Some(0) },
    )
}
