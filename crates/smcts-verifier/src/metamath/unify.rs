//! First-order unification with occurs check.

use super::formula::Term;
use std::collections::BTreeMap;

pub(super) type Bindings = BTreeMap<u32, Term>;

pub(super) fn resolve(t: &Term, b: &Bindings) -> Term {
    t.map(&|leaf| match leaf {
        Term::Meta(m) => b.get(m).map(|t| resolve(t, b)),
        _ => None,
    })
}

fn occurs(m: u32, t: &Term, b: &Bindings) -> bool {
    match t {
        Term::Var(_) => false,
        Term::Meta(x) => *x == m || b.get(x).is_some_and(|t| occurs(m, t, b)),
        Term::App(_, args) => args.iter().any(|a| occurs(m, a, b)),
    }
}

/// Unify `pattern` (metas shifted by `shift`) with `target`.
pub(super) fn unify(pattern: &Term, shift: u32, target: &Term, b: &mut Bindings) -> bool {
    if let Term::Meta(m) = pattern {
        let m = m + shift;
        if let Some(bound) = b.get(&m).cloned() {
            return unify(&bound, 0, target, b);
        }
        if matches!(target, Term::Meta(x) if *x == m) {
            return true;
        }
        if let Term::Meta(x) = target
            && let Some(bound) = b.get(x).cloned()
        {
            return unify(&Term::Meta(m), 0, &bound, b);
        }
        if occurs(m, target, b) {
            return false;
        }
        b.insert(m, target.clone());
        return true;
    }
    match (pattern, target) {
        (_, Term::Meta(_)) => {
            let shifted = pattern.map(&|leaf| match leaf {
                Term::Meta(m) => Some(Term::Meta(m + shift)),
                _ => None,
            });
            unify(target, 0, &shifted, b)
        }
        (Term::Var(x), Term::Var(y)) => x == y,
        (Term::App(f, xs), Term::App(g, ys)) => {
            f == g && xs.iter().zip(ys).all(|(x, y)| unify(x, shift, y, b))
        }
        _ => false,
    }
}
