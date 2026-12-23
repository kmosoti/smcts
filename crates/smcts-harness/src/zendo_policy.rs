use crate::config::ZendoMaskMode;
use crate::schemas::pick_splitting_koan;
use smcts_core::types::ActionId;
use smcts_jepa::{ZENDO_EXP_COUNT, ZENDO_MOVE_COUNT, ZENDO_RULE_COUNT};
use smcts_verifier::{
    HypothesisVerdict, Koan, Piece, ZColor, ZOrientation, ZShape, ZSize, ZendoEnv, ZendoRule,
};
use std::collections::BTreeSet;

pub const ZENDO_RULE_ACTION_BASE: u16 = 30;
pub const ZENDO_EXP_KOAN_ACTION_BASE: u16 = 2;
pub const ZENDO_EXP_KOAN_SLOTS: usize = ZENDO_EXP_COUNT;

/// Canonical single-step move catalog shared identically by harvest and evaluation (`0..91`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZendoMove {
    TestKoan(u8),
    SubmitRule(u8),
}

impl ZendoMove {
    #[must_use]
    pub const fn from_move_id(move_id: usize) -> Self {
        let m = move_id % ZENDO_MOVE_COUNT;
        if m < ZENDO_EXP_COUNT {
            Self::TestKoan(m as u8)
        } else {
            Self::SubmitRule((m - ZENDO_EXP_COUNT) as u8)
        }
    }

    #[must_use]
    pub const fn to_move_id(self) -> usize {
        match self {
            Self::TestKoan(slot) => (slot as usize) % ZENDO_EXP_COUNT,
            Self::SubmitRule(r) => ZENDO_EXP_COUNT + ((r as usize) % ZENDO_RULE_COUNT),
        }
    }

    #[must_use]
    pub const fn action_id(self) -> ActionId {
        match self {
            Self::TestKoan(slot) => ActionId(ZENDO_EXP_KOAN_ACTION_BASE + (slot as u16)),
            Self::SubmitRule(r) => ActionId(ZENDO_RULE_ACTION_BASE + (r as u16)),
        }
    }

    #[must_use]
    pub fn from_action_id(a: ActionId) -> usize {
        if a.0 >= ZENDO_RULE_ACTION_BASE {
            ZENDO_EXP_COUNT + usize::from(a.0 - ZENDO_RULE_ACTION_BASE)
        } else if a.0 >= ZENDO_EXP_KOAN_ACTION_BASE {
            usize::from(a.0 - ZENDO_EXP_KOAN_ACTION_BASE)
        } else {
            0
        }
    }
}

#[must_use]
pub fn build_zendo_mask(
    mode: ZendoMaskMode,
    tried_moves: &BTreeSet<usize>,
    all_rules: &[ZendoRule],
    consistent: &[ZendoRule],
) -> Option<[bool; ZENDO_MOVE_COUNT]> {
    match mode {
        ZendoMaskMode::None => None,
        ZendoMaskMode::RefutedOnly => {
            let mut m = [true; ZENDO_MOVE_COUNT];
            for &mv in tried_moves {
                if mv < ZENDO_MOVE_COUNT {
                    m[mv] = false;
                }
            }
            Some(m)
        }
        ZendoMaskMode::ClueConsistent => {
            let mut m = [false; ZENDO_MOVE_COUNT];
            for (slot, entry) in m.iter_mut().enumerate().take(ZENDO_EXP_COUNT) {
                *entry = !tried_moves.contains(&slot);
            }
            for (r, rule) in all_rules.iter().enumerate() {
                let mv = ZENDO_EXP_COUNT + r;
                if mv < ZENDO_MOVE_COUNT {
                    m[mv] = consistent.contains(rule) && !tried_moves.contains(&mv);
                }
            }
            Some(m)
        }
    }
}

/// Records an executed Zendo move so deterministic koan probes (`0..25`) and refuted rule
/// submissions (`25..91`) are never repeated under masked evaluation modes.
pub fn record_tried_zendo_move(
    tried_moves: &mut BTreeSet<usize>,
    cem_actions: &[usize],
    cell_blocked: bool,
    allow_oracle: bool,
    solved: bool,
) {
    if !cell_blocked
        && !allow_oracle
        && !solved
        && let Some(&raw_mv) = cem_actions.first()
    {
        tried_moves.insert(raw_mv % ZENDO_MOVE_COUNT);
    }
}

/// Synthesizes a deterministic, oracle-free Zendo `Koan` probe from slot `0..25`.
/// Slots `0..14` isolate all 14 `FeatureAtom` values; slots `14..20` test 2–3 piece
/// conjunctions and counts; slots `20..25` test 1–4 piece color and grounded parity.
#[must_use]
pub fn synthesize_experiment_koan(slot: usize) -> Koan {
    let s = slot % ZENDO_EXP_KOAN_SLOTS;
    let count = match s {
        0..=13 => 1usize,
        14..=19 => 2 + (s % 2),
        _ => (s - 19).clamp(1, 4),
    };
    let mut pieces = Vec::with_capacity(count);
    for k in 0..count {
        let (col, sz, sh, ori, grd) = match s {
            0..=2 => (s, k % 3, k % 3, k % 3, true),
            3..=5 => (k % 3, s - 3, (k + 1) % 3, k % 3, false),
            6..=8 => ((k + 1) % 3, k % 3, s - 6, (k + 1) % 3, true),
            9..=11 => (k % 3, (k + 1) % 3, k % 3, s - 9, false),
            12 => (0, 1, 0, 0, true),
            13 => (1, 1, 1, 1, false),
            14..=19 => (
                (s + k) % 3,
                (s / 2 + k) % 3,
                ((s - 14) + k) % 3,
                ((s - 14) / 2 + k) % 3,
                ((s + k) & 1) == 0,
            ),
            _ => (
                (s - 20) % 3,
                k % 3,
                (s + k) % 3,
                (k + 1) % 3,
                (s & 1) == 0 || (k & 1) == 0,
            ),
        };
        pieces.push(Piece {
            color: ZColor::ALL[col],
            size: ZSize::ALL[sz],
            shape: ZShape::ALL[sh],
            orientation: ZOrientation::ALL[ori],
            grounded: grd,
        });
    }
    Koan { pieces }
}

/// Executes a single unified Zendo move (`0..91`) with zero oracle leakage outside `ORACLE`.
pub fn select_zendo_step(
    env: &mut ZendoEnv,
    all_rules: &[ZendoRule],
    consistent: &[ZendoRule],
    cem_actions: &[usize],
    allow_oracle: bool,
    cell_blocked: bool,
    verifier_calls: &mut usize,
) -> (Vec<ActionId>, bool, bool, Option<usize>) {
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
    let raw_move = cem_actions.first().copied().unwrap_or(0);
    let mv = ZendoMove::from_move_id(raw_move);
    let aid = mv.action_id();
    if cell_blocked {
        return (vec![aid], false, env.snapshot().solved, Some(0));
    }
    match mv {
        ZendoMove::TestKoan(slot) => {
            let koan = synthesize_experiment_koan(usize::from(slot));
            *verifier_calls += 1;
            let ok = env.test_koan(koan).is_ok();
            (vec![aid], ok, env.snapshot().solved, None)
        }
        ZendoMove::SubmitRule(r_idx) => {
            let rule = all_rules[usize::from(r_idx) % all_rules.len()];
            *verifier_calls += 1;
            let v = env.submit_hypothesis(rule);
            let ok = matches!(v, HypothesisVerdict::Accepted);
            (
                vec![aid],
                ok,
                env.snapshot().solved,
                if ok { None } else { Some(0) },
            )
        }
    }
}
