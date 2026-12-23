//! Backward proof search as a deterministic transition system over open goals.

use super::db::{Database, StmtKind, Sym};
use super::formula::{Grammar, Term};
use super::unify::{Bindings, resolve, unify};

/// States larger than this are not generated.
pub const MAX_STATE_SIZE: usize = 160;
pub const MAX_OPEN_GOALS: usize = 8;

/// A library assertion with its variables renumbered to `Meta(0..vars.len())`.
#[derive(Debug, Clone)]
pub struct Lemma {
    pub stmt: usize,
    pub vars: Vec<Sym>,
    pub hyps: Vec<Term>,
    pub goal: Term,
}

/// The theorem to prove. Its variables stay fixed.
#[derive(Debug, Clone)]
pub struct Task {
    pub stmt: usize,
    pub hyps: Vec<Term>,
    pub hyp_stmts: Vec<usize>,
    pub goal: Term,
    /// Number of leading library lemmas that precede the theorem.
    pub usable: usize,
}

#[derive(Debug, Clone)]
pub struct Library {
    pub grammar: Grammar,
    pub lemmas: Vec<Lemma>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Hyp(u32),
    Lemma(u32),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct State {
    pub goals: Vec<Term>,
    pub next_meta: u32,
}

/// What one action did, enough to rebuild the proof.
#[derive(Debug, Clone)]
pub struct Transition {
    pub state: State,
    pub goal_index: usize,
    pub first_meta: u32,
    pub bindings: Bindings,
}

/// Alternative and superseded library proofs are neither tasks nor lemmas.
#[must_use]
pub fn is_variant_label(label: &str) -> bool {
    ["ALT", "OLD"].iter().any(|tag| {
        label.rfind(tag).is_some_and(|i| {
            label[i + tag.len()..]
                .bytes()
                .all(|b| b.is_ascii_alphabetic())
        })
    })
}

impl Library {
    #[must_use]
    pub fn from_db(db: &Database) -> Option<Self> {
        let grammar = Grammar::from_db(db)?;
        let mut lemmas = Vec::new();
        for (stmt, st) in db.statements.iter().enumerate() {
            let assertion = matches!(st.kind, StmtKind::Axiom | StmtKind::Theorem);
            if !assertion || is_variant_label(&st.label) {
                continue;
            }
            let Some((_, hyps, goal)) = split_assertion(db, &grammar, stmt) else {
                continue;
            };
            let floats = st.hyps.iter().map(|&h| &db.statements[h]);
            let vars: Vec<Sym> = floats
                .filter(|h| h.kind == StmtKind::Floating)
                .map(|h| h.expr[1])
                .collect();
            let number = |t: &Term| match t {
                Term::Var(v) => vars
                    .iter()
                    .position(|x| x == v)
                    .map(|i| Term::Meta(i as u32)),
                _ => None,
            };
            let hyps = hyps.iter().map(|h| h.map(&number)).collect();
            let goal = goal.map(&number);
            lemmas.push(Lemma {
                stmt,
                vars,
                hyps,
                goal,
            });
        }
        Some(Self { grammar, lemmas })
    }

    /// Keep every axiom and definition but only the first `cap` theorems. The axioms are complete
    /// for propositional logic, so tasks stay provable and only get deeper.
    pub fn limit_theorems(&mut self, db: &Database, cap: usize) {
        let mut kept = 0usize;
        self.lemmas.retain(|l| {
            let theorem = db.statements[l.stmt].kind == StmtKind::Theorem;
            kept += usize::from(theorem);
            !theorem || kept <= cap
        });
    }

    /// `None` when the theorem is outside the propositional fragment.
    #[must_use]
    pub fn task(&self, db: &Database, stmt: usize) -> Option<Task> {
        let (hyp_stmts, hyps, goal) = split_assertion(db, &self.grammar, stmt)?;
        Some(Task {
            stmt,
            hyps,
            hyp_stmts,
            goal,
            usable: self.lemmas.partition_point(|l| l.stmt < stmt),
        })
    }
}

fn split_assertion(
    db: &Database,
    g: &Grammar,
    stmt: usize,
) -> Option<(Vec<usize>, Vec<Term>, Term)> {
    let st = &db.statements[stmt];
    let goal = g.parse_assertion(&st.expr)?;
    let (mut ids, mut hyps) = (Vec::new(), Vec::new());
    for &h in &st.hyps {
        let hyp = &db.statements[h];
        if hyp.kind == StmtKind::Essential {
            hyps.push(g.parse_assertion(&hyp.expr)?);
            ids.push(h);
        } else if !g.is_wff(hyp.expr[0]) {
            return None;
        }
    }
    Some((ids, hyps, goal))
}

fn meta_count(t: &Term) -> usize {
    let mut n = 0;
    t.visit(&mut |t| n += usize::from(matches!(t, Term::Meta(_))));
    n
}

impl State {
    #[must_use]
    pub fn initial(task: &Task) -> Self {
        Self {
            goals: vec![task.goal.clone()],
            next_meta: 0,
        }
    }

    #[must_use]
    pub fn is_solved(&self) -> bool {
        self.goals.is_empty()
    }

    #[must_use]
    pub fn size(&self) -> usize {
        self.goals.iter().map(Term::size).sum()
    }

    /// The goal every action applies to: fewest metavariables per node, then largest, then first.
    /// A bare metavariable matches everything, so it is always left until last.
    #[must_use]
    pub fn focus(&self) -> Option<usize> {
        (0..self.goals.len()).min_by(|&i, &j| {
            let (a, b) = (&self.goals[i], &self.goals[j]);
            let (sa, sb) = (a.size(), b.size());
            (meta_count(a) * sb)
                .cmp(&(meta_count(b) * sa))
                .then(sb.cmp(&sa))
                .then(i.cmp(&j))
        })
    }

    /// Metavariables renumbered by first use, so equal states compare equal.
    #[must_use]
    pub fn canonical(&self) -> Vec<Term> {
        let mut order = Vec::new();
        for g in &self.goals {
            g.visit(&mut |t| {
                if let Term::Meta(m) = t
                    && !order.contains(m)
                {
                    order.push(*m);
                }
            });
        }
        let rename = |t: &Term| match t {
            Term::Meta(m) => order
                .iter()
                .position(|x| x == m)
                .map(|i| Term::Meta(i as u32)),
            _ => None,
        };
        self.goals.iter().map(|g| g.map(&rename)).collect()
    }

    /// Apply one action to the focused goal. `None` means the action is illegal here.
    #[must_use]
    pub fn apply(&self, lib: &Library, task: &Task, action: Action) -> Option<Transition> {
        let goal_index = self.focus()?;
        let goal = &self.goals[goal_index];
        let mut bindings = Bindings::new();
        let (new_goals, next_meta): (&[Term], u32) = match action {
            Action::Hyp(i) => {
                let ok = unify(task.hyps.get(i as usize)?, 0, goal, &mut bindings);
                ok.then_some((&[][..], self.next_meta))?
            }
            Action::Lemma(i) => {
                let lemma = lib.lemmas[..task.usable].get(i as usize)?;
                let ok = unify(&lemma.goal, self.next_meta, goal, &mut bindings);
                ok.then_some((&lemma.hyps[..], self.next_meta + lemma.vars.len() as u32))?
            }
        };
        if self.goals.len() - 1 + new_goals.len() > MAX_OPEN_GOALS {
            return None;
        }
        let shift = |t: &Term| match t {
            Term::Meta(m) => Some(Term::Meta(m + self.next_meta)),
            _ => None,
        };
        let mut goals = Vec::with_capacity(self.goals.len() + new_goals.len());
        for (i, g) in self.goals.iter().enumerate() {
            if i == goal_index {
                goals.extend(new_goals.iter().map(|h| resolve(&h.map(&shift), &bindings)));
            } else {
                goals.push(resolve(g, &bindings));
            }
        }
        let state = Self { goals, next_meta };
        (state.size() <= MAX_STATE_SIZE).then_some(Transition {
            state,
            goal_index,
            first_meta: self.next_meta,
            bindings,
        })
    }

    /// Every legal action in a fixed order.
    #[must_use]
    pub fn legal(&self, lib: &Library, task: &Task) -> Vec<(Action, Transition)> {
        let hyps = (0..task.hyps.len() as u32).map(Action::Hyp);
        let lemmas = (0..task.usable as u32).map(Action::Lemma);
        hyps.chain(lemmas)
            .filter_map(|a| self.apply(lib, task, a).map(|t| (a, t)))
            .collect()
    }
}
