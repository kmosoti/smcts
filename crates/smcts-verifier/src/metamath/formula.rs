//! Tree form of the propositional fragment, derived from the database's own syntax axioms.

use super::db::{Database, StmtKind, Sym};
use super::semantics::BoolFn;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Term {
    Var(Sym),
    Meta(u32),
    App(u16, Vec<Term>),
}

impl Term {
    #[must_use]
    pub fn size(&self) -> usize {
        match self {
            Self::Var(_) | Self::Meta(_) => 1,
            Self::App(_, args) => 1 + args.iter().map(Self::size).sum::<usize>(),
        }
    }

    pub fn visit(&self, f: &mut impl FnMut(&Self)) {
        f(self);
        if let Self::App(_, args) = self {
            args.iter().for_each(|a| a.visit(f));
        }
    }

    /// Replace variables and metavariables bottom-up.
    #[must_use]
    pub fn map(&self, f: &impl Fn(&Self) -> Option<Self>) -> Self {
        match self {
            Self::App(op, args) => Self::App(*op, args.iter().map(|a| a.map(f)).collect()),
            leaf => f(leaf).unwrap_or_else(|| leaf.clone()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Slot {
    Tok(Sym),
    Arg(usize),
}

#[derive(Debug, Clone)]
struct Op {
    stmt: usize,
    slots: Vec<Slot>,
    arity: usize,
    meaning: BoolFn,
}

#[derive(Debug, Clone)]
pub struct Grammar {
    ops: Vec<Op>,
    wff: Sym,
    turnstile: Sym,
    /// `(variable, its $f statement)` for every outermost wff variable.
    vars: Vec<(Sym, usize)>,
}

type Memo = Vec<Option<Option<(Term, usize)>>>;

impl Grammar {
    /// Collect every connective whose arguments are all wffs and whose meaning is known.
    #[must_use]
    pub fn from_db(db: &Database) -> Option<Self> {
        let (wff, turnstile) = (db.symbol("wff")?, db.symbol("|-")?);
        let mut g = Self {
            ops: Vec::new(),
            wff,
            turnstile,
            vars: Vec::new(),
        };
        for (i, st) in db.statements.iter().enumerate() {
            if st.expr[0] != wff {
                continue;
            }
            if st.kind == StmtKind::Floating && st.scope_end == usize::MAX {
                g.vars.push((st.expr[1], i));
            }
            let all_wff = st.hyps.iter().all(|&h| {
                let h = &db.statements[h];
                h.kind == StmtKind::Floating && h.expr[0] == wff
            });
            let Some(meaning) = BoolFn::of_syntax_axiom(&st.label) else {
                continue;
            };
            if st.kind != StmtKind::Axiom || !all_wff {
                continue;
            }
            let arg = |s: Sym| st.hyps.iter().position(|&h| db.statements[h].expr[1] == s);
            let slots = st.expr[1..]
                .iter()
                .map(|&s| arg(s).map_or(Slot::Tok(s), Slot::Arg))
                .collect();
            g.ops.push(Op {
                stmt: i,
                slots,
                arity: st.hyps.len(),
                meaning,
            });
        }
        Some(g)
    }

    #[must_use]
    pub fn meaning(&self, op: u16) -> BoolFn {
        self.ops[usize::from(op)].meaning
    }

    #[must_use]
    pub fn wff_vars(&self) -> &[(Sym, usize)] {
        &self.vars
    }

    /// Parse a `|- wff` expression. `None` means it is outside the fragment.
    #[must_use]
    pub fn parse_assertion(&self, expr: &[Sym]) -> Option<Term> {
        if expr.first() != Some(&self.turnstile) {
            return None;
        }
        let toks = &expr[1..];
        let mut memo: Memo = vec![None; toks.len()];
        match self.parse_at(toks, 0, &mut memo) {
            Some((t, end)) if end == toks.len() => Some(t),
            _ => None,
        }
    }

    fn parse_at(&self, toks: &[Sym], pos: usize, memo: &mut Memo) -> Option<(Term, usize)> {
        let first = *toks.get(pos)?;
        if self.vars.iter().any(|&(v, _)| v == first) {
            return Some((Term::Var(first), pos + 1));
        }
        if let Some(known) = &memo[pos] {
            return known.clone();
        }
        let found = self
            .ops
            .iter()
            .enumerate()
            .find_map(|(i, op)| self.parse_op(i as u16, op, toks, pos, memo));
        memo[pos] = Some(found.clone());
        found
    }

    fn parse_op(
        &self,
        id: u16,
        op: &Op,
        toks: &[Sym],
        start: usize,
        memo: &mut Memo,
    ) -> Option<(Term, usize)> {
        let mut args = vec![Term::Meta(0); op.arity];
        let mut pos = start;
        for slot in &op.slots {
            match *slot {
                Slot::Tok(t) if toks.get(pos) == Some(&t) => pos += 1,
                // A connective may not start with an argument (no left recursion).
                Slot::Tok(_) => return None,
                Slot::Arg(_) if pos == start => return None,
                Slot::Arg(k) => (args[k], pos) = self.parse_at(toks, pos, memo)?,
            }
        }
        Some((Term::App(id, args), pos))
    }

    /// Append the citations that build `wff t` on the proof stack. Metavariables left open by
    /// the search are unconstrained and become the first variable.
    pub fn push_syntax_proof(&self, t: &Term, out: &mut Vec<usize>) {
        match t {
            Term::Var(v) => {
                let f = self.vars.iter().find(|(x, _)| x == v);
                out.push(f.map_or(self.vars[0].1, |&(_, stmt)| stmt));
            }
            Term::Meta(_) => out.push(self.vars[0].1),
            Term::App(op, args) => {
                args.iter().for_each(|a| self.push_syntax_proof(a, out));
                out.push(self.ops[usize::from(*op)].stmt);
            }
        }
    }

    #[must_use]
    pub fn is_wff(&self, typecode: Sym) -> bool {
        typecode == self.wff
    }
}
