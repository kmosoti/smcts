//! Truth-table semantics. A refutation carries an assignment that can be rechecked on its own.

use super::db::Sym;
use super::formula::{Grammar, Term};

/// Limits beyond which the verdict is `Unknown`.
pub const MAX_VARS: usize = 12;
pub const MAX_METAS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolFn {
    Not,
    Imp,
    Iff,
    And,
    Or,
    IfElse,
    Or3,
    And3,
    Nand,
    Xor,
    Nor,
    True,
    False,
    Sum,
    Carry,
}

impl BoolFn {
    #[must_use]
    pub fn of_syntax_axiom(label: &str) -> Option<Self> {
        Some(match label {
            "wn" => Self::Not,
            "wi" => Self::Imp,
            "wb" => Self::Iff,
            "wa" => Self::And,
            "wo" => Self::Or,
            "wif" => Self::IfElse,
            "w3o" => Self::Or3,
            "w3a" => Self::And3,
            "wnan" => Self::Nand,
            "wxo" => Self::Xor,
            "wnor" => Self::Nor,
            "wtru" => Self::True,
            "wfal" => Self::False,
            "whad" => Self::Sum,
            "wcad" => Self::Carry,
            _ => return None,
        })
    }

    /// Evaluate on 64 assignments at once.
    #[must_use]
    pub fn eval(self, a: &[u64]) -> u64 {
        match self {
            Self::Not => !a[0],
            Self::Imp => !a[0] | a[1],
            Self::Iff => !(a[0] ^ a[1]),
            Self::And => a[0] & a[1],
            Self::Or => a[0] | a[1],
            Self::IfElse => (a[0] & a[1]) | (!a[0] & a[2]),
            Self::Or3 => a[0] | a[1] | a[2],
            Self::And3 => a[0] & a[1] & a[2],
            Self::Nand => !(a[0] & a[1]),
            Self::Xor => a[0] ^ a[1],
            Self::Nor => !(a[0] | a[1]),
            Self::True => !0,
            Self::False => 0,
            Self::Sum => a[0] ^ a[1] ^ a[2],
            Self::Carry => (a[0] & a[1]) | (a[2] & (a[0] ^ a[1])),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Countermodel {
    pub assignment: Vec<(Sym, bool)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Completable in principle: classical propositional calculus is complete.
    Live,
    Refuted(Countermodel),
    Unknown,
}

fn collect(terms: &[&[Term]]) -> (Vec<Sym>, Vec<u32>) {
    let (mut vars, mut metas) = (Vec::new(), Vec::new());
    for t in terms.iter().flat_map(|ts| ts.iter()) {
        t.visit(&mut |t| match t {
            Term::Var(v) => vars.push(*v),
            Term::Meta(m) => metas.push(*m),
            Term::App(..) => {}
        });
    }
    for v in [&mut vars, &mut metas] {
        v.sort_unstable();
        v.dedup();
    }
    (vars, metas)
}

/// Truth values of variable `i` over the 64 assignments in block `word`.
fn var_word(i: usize, word: usize) -> u64 {
    const LOW: [u64; 6] = [
        0xAAAA_AAAA_AAAA_AAAA,
        0xCCCC_CCCC_CCCC_CCCC,
        0xF0F0_F0F0_F0F0_F0F0,
        0xFF00_FF00_FF00_FF00,
        0xFFFF_0000_FFFF_0000,
        0xFFFF_FFFF_0000_0000,
    ];
    match LOW.get(i) {
        Some(&w) => w,
        None if (word >> (i - 6)) & 1 == 1 => !0,
        None => 0,
    }
}

fn eval(g: &Grammar, t: &Term, leaf: &impl Fn(&Term) -> u64) -> u64 {
    match t {
        Term::App(op, args) => {
            let mut buf = [0u64; 3];
            for (slot, a) in buf.iter_mut().zip(args) {
                *slot = eval(g, a, leaf);
            }
            g.meaning(*op).eval(&buf)
        }
        leaf_term => leaf(leaf_term),
    }
}

/// Decide whether all `goals` can still be proved together from `hyps` for some choice of the
/// metavariables. A metavariable may stand for any wff, hence for any Boolean function of the
/// variables, so its value may be picked independently for each assignment.
#[must_use]
pub fn judge(g: &Grammar, hyps: &[Term], goals: &[Term]) -> Verdict {
    let (vars, metas) = collect(&[hyps, goals]);
    if vars.len() > MAX_VARS || metas.len() > MAX_METAS {
        return Verdict::Unknown;
    }
    let rows = 1usize << vars.len();
    for word in 0..rows.div_ceil(64) {
        let used = if rows < 64 { (1u64 << rows) - 1 } else { !0 };
        let value = |t: &Term, choice: usize| match t {
            Term::Var(v) => var_word(vars.partition_point(|x| x < v), word),
            Term::Meta(m) if (choice >> metas.partition_point(|x| x < m)) & 1 == 1 => !0,
            _ => 0,
        };
        let all = |ts: &[Term], c: usize| {
            ts.iter().fold(!0u64, |acc, t| match acc {
                0 => 0,
                _ => acc & eval(g, t, &|leaf| value(leaf, c)),
            })
        };
        let mut open = used & all(hyps, 0);
        for choice in 0..1usize << metas.len() {
            if open == 0 {
                break;
            }
            open &= !all(goals, choice);
        }
        if open != 0 {
            let row = word * 64 + open.trailing_zeros() as usize;
            let assignment = vars
                .iter()
                .enumerate()
                .map(|(i, &v)| (v, (row >> i) & 1 == 1));
            return Verdict::Refuted(Countermodel {
                assignment: assignment.collect(),
            });
        }
    }
    Verdict::Live
}

/// Recheck a refutation one assignment at a time, without the block evaluation used to find it.
#[must_use]
pub fn confirms(g: &Grammar, hyps: &[Term], goals: &[Term], cm: &Countermodel) -> bool {
    fn truth(g: &Grammar, t: &Term, cm: &Countermodel, metas: &[(u32, bool)]) -> Option<bool> {
        match t {
            Term::Var(v) => cm.assignment.iter().find(|(x, _)| x == v).map(|p| p.1),
            Term::Meta(m) => metas.iter().find(|(x, _)| x == m).map(|p| p.1),
            Term::App(op, args) => {
                let vals: Option<Vec<u64>> = args
                    .iter()
                    .map(|a| truth(g, a, cm, metas).map(u64::from))
                    .collect();
                Some(g.meaning(*op).eval(&vals?) & 1 == 1)
            }
        }
    }
    let (_, metas) = collect(&[hyps, goals]);
    let hyps_hold = hyps.iter().all(|h| truth(g, h, cm, &[]) == Some(true));
    hyps_hold
        && metas.len() <= MAX_METAS
        && (0..1usize << metas.len()).all(|c| {
            let pick: Vec<(u32, bool)> = metas
                .iter()
                .enumerate()
                .map(|(i, &m)| (m, (c >> i) & 1 == 1))
                .collect();
            goals.iter().any(|t| truth(g, t, cm, &pick) == Some(false))
        })
}
