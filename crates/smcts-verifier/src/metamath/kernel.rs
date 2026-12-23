//! Proof kernel: the only code whose correctness decides whether a proof is accepted.

use super::db::{Database, StmtKind, Sym};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProofViolation {
    NotATheorem,
    Incomplete,
    UnknownLabel,
    /// Cites itself or a later statement.
    ForwardReference,
    HypothesisOutOfScope,
    MalformedCompression,
    StackUnderflow,
    TypeMismatch,
    HypothesisMismatch,
    DistinctVariable,
    /// The proof ends with anything other than exactly the claimed statement.
    WrongConclusion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Cite(usize),
    Save,
    Recall(usize),
}

/// Decode the stored proof of theorem `idx` into kernel steps.
///
/// # Errors
/// Returns the first decoding problem.
pub fn decode(db: &Database, idx: usize) -> Result<Vec<Step>, ProofViolation> {
    if db.statements[idx].kind != StmtKind::Theorem {
        return Err(ProofViolation::NotATheorem);
    }
    let mut toks = db.proof_tokens(idx).peekable();
    let cite = |t: &str| match t {
        "?" => Err(ProofViolation::Incomplete),
        _ => db.find(t).ok_or(ProofViolation::UnknownLabel),
    };
    if toks.peek() != Some(&"(") {
        return toks.map(|t| cite(t).map(Step::Cite)).collect();
    }
    toks.next();
    let mut refs = db.statements[idx].hyps.clone();
    let mandatory = refs.len();
    loop {
        match toks.next() {
            Some(")") => break,
            Some(t) => {
                let r = cite(t)?;
                if refs[..mandatory].contains(&r) {
                    return Err(ProofViolation::MalformedCompression);
                }
                refs.push(r);
            }
            None => return Err(ProofViolation::MalformedCompression),
        }
    }
    let (mut steps, mut acc, mut saved, mut can_save) = (Vec::new(), 0usize, 0usize, false);
    for ch in toks.flat_map(str::bytes) {
        match ch {
            b'A'..=b'T' => {
                let k = acc * 20 + usize::from(ch - b'A');
                acc = 0;
                if let Some(&r) = refs.get(k) {
                    steps.push(Step::Cite(r));
                } else if k - refs.len() < saved {
                    steps.push(Step::Recall(k - refs.len()));
                } else {
                    return Err(ProofViolation::MalformedCompression);
                }
                can_save = true;
            }
            b'U'..=b'Y' => {
                acc = acc
                    .checked_mul(5)
                    .and_then(|a| a.checked_add(usize::from(ch - b'U') + 1))
                    .filter(|a| *a < usize::MAX / 32)
                    .ok_or(ProofViolation::MalformedCompression)?;
                can_save = false;
            }
            b'Z' if can_save && acc == 0 => {
                steps.push(Step::Save);
                saved += 1;
                can_save = false;
            }
            b'?' => return Err(ProofViolation::Incomplete),
            _ => return Err(ProofViolation::MalformedCompression),
        }
    }
    if acc != 0 {
        return Err(ProofViolation::MalformedCompression);
    }
    Ok(steps)
}

#[derive(Default)]
struct Stack {
    syms: Vec<Sym>,
    starts: Vec<usize>,
}

impl Stack {
    fn push(&mut self, e: &[Sym]) {
        self.starts.push(self.syms.len());
        self.syms.extend_from_slice(e);
    }

    fn entry(&self, i: usize) -> &[Sym] {
        let end = self.starts.get(i + 1).copied().unwrap_or(self.syms.len());
        &self.syms[self.starts[i]..end]
    }
}

fn substitute(expr: &[Sym], subst: &BTreeMap<Sym, &[Sym]>, out: &mut Vec<Sym>) {
    out.clear();
    for s in expr {
        match subst.get(s) {
            Some(r) => out.extend_from_slice(r),
            None => out.push(*s),
        }
    }
}

fn apply(
    db: &Database,
    target: usize,
    cited: usize,
    stack: &mut Stack,
) -> Result<(), ProofViolation> {
    let st = &db.statements[cited];
    let base = stack
        .starts
        .len()
        .checked_sub(st.hyps.len())
        .ok_or(ProofViolation::StackUnderflow)?;
    let mut subst: BTreeMap<Sym, &[Sym]> = BTreeMap::new();
    let mut buf = Vec::new();
    // Two passes: an $e may precede the $f of a variable it mentions.
    for (k, &h) in st.hyps.iter().enumerate() {
        let (hyp, arg) = (&db.statements[h], stack.entry(base + k));
        if hyp.kind == StmtKind::Floating {
            if arg.first() != hyp.expr.first() {
                return Err(ProofViolation::TypeMismatch);
            }
            subst.insert(hyp.expr[1], &arg[1..]);
        }
    }
    for (k, &h) in st.hyps.iter().enumerate() {
        let hyp = &db.statements[h];
        if hyp.kind == StmtKind::Essential {
            substitute(&hyp.expr, &subst, &mut buf);
            if buf != stack.entry(base + k) {
                return Err(ProofViolation::HypothesisMismatch);
            }
        }
    }
    let allowed = &db.statements[target].scope_dv;
    let is_var = |s: &&Sym| db.is_var[**s as usize];
    for (a, b) in &st.dv {
        for &x in subst[a].iter().filter(is_var) {
            for &y in subst[b].iter().filter(is_var) {
                if x == y || !allowed.contains(&(x.min(y), x.max(y))) {
                    return Err(ProofViolation::DistinctVariable);
                }
            }
        }
    }
    substitute(&st.expr, &subst, &mut buf);
    if let Some(&start) = stack.starts.get(base) {
        stack.syms.truncate(start);
    }
    stack.starts.truncate(base);
    stack.push(&buf);
    Ok(())
}

/// Check that `steps` prove statement `target` from its hypotheses and earlier assertions.
///
/// # Errors
/// Returns the first violation.
pub fn check(db: &Database, target: usize, steps: &[Step]) -> Result<(), ProofViolation> {
    let mut stack = Stack::default();
    let mut saved: Vec<Vec<Sym>> = Vec::new();
    for step in steps {
        match *step {
            Step::Cite(i) if i >= target => return Err(ProofViolation::ForwardReference),
            Step::Cite(i) => match db.statements[i].kind {
                StmtKind::Floating | StmtKind::Essential => {
                    if db.statements[i].scope_end <= target {
                        return Err(ProofViolation::HypothesisOutOfScope);
                    }
                    stack.push(&db.statements[i].expr);
                }
                StmtKind::Axiom | StmtKind::Theorem => apply(db, target, i, &mut stack)?,
            },
            Step::Save => {
                let top = stack.starts.len().checked_sub(1);
                let top = top.ok_or(ProofViolation::StackUnderflow)?;
                saved.push(stack.entry(top).to_vec());
            }
            Step::Recall(k) => {
                let e = saved.get(k).ok_or(ProofViolation::MalformedCompression)?;
                stack.push(e);
            }
        }
    }
    if stack.starts.len() == 1 && stack.entry(0) == db.statements[target].expr {
        Ok(())
    } else {
        Err(ProofViolation::WrongConclusion)
    }
}

/// Decode and check the stored proof of theorem `idx`.
///
/// # Errors
/// Returns the first violation.
pub fn verify(db: &Database, idx: usize) -> Result<(), ProofViolation> {
    check(db, idx, &decode(db, idx)?)
}
