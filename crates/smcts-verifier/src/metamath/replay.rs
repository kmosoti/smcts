//! Rebuild ordinary Metamath proofs from action sequences, and inspect stored proofs.

use super::db::{Database, StmtKind};
use super::formula::Term;
use super::goal::{Action, Library, State, Task};
use super::kernel::{Step, decode};
use super::unify::{Bindings, resolve};

struct Node {
    action: Option<Action>,
    first_meta: u32,
    children: Vec<usize>,
}

/// Turn a finished action sequence into kernel steps. The result is still unverified.
#[must_use]
pub fn build_proof(
    db: &Database,
    lib: &Library,
    task: &Task,
    path: &[Action],
) -> Option<Vec<Step>> {
    let mut state = State::initial(task);
    let mut nodes = vec![Node {
        action: None,
        first_meta: 0,
        children: Vec::new(),
    }];
    let (mut open, mut bindings) = (vec![0usize], Bindings::new());
    for &action in path {
        let tr = state.apply(lib, task, action)?;
        let count = match action {
            Action::Hyp(_) => 0,
            Action::Lemma(i) => lib.lemmas[i as usize].hyps.len(),
        };
        let children: Vec<usize> = (nodes.len()..nodes.len() + count).collect();
        nodes.extend(children.iter().map(|_| Node {
            action: None,
            first_meta: 0,
            children: Vec::new(),
        }));
        let node = open[tr.goal_index];
        open.splice(tr.goal_index..=tr.goal_index, children.iter().copied());
        nodes[node] = Node {
            action: Some(action),
            first_meta: tr.first_meta,
            children,
        };
        bindings.extend(tr.bindings);
        state = tr.state;
    }
    let mut out = Vec::new();
    state.is_solved().then_some(())?;
    emit(db, lib, task, &nodes, &bindings, 0, &mut out)?;
    Some(out.into_iter().map(Step::Cite).collect())
}

fn emit(
    db: &Database,
    lib: &Library,
    task: &Task,
    nodes: &[Node],
    b: &Bindings,
    at: usize,
    out: &mut Vec<usize>,
) -> Option<()> {
    let node = &nodes[at];
    let lemma = match node.action? {
        Action::Hyp(i) => {
            out.push(task.hyp_stmts[i as usize]);
            return Some(());
        }
        Action::Lemma(i) => &lib.lemmas[i as usize],
    };
    let mut children = node.children.iter();
    for &h in &db.statements[lemma.stmt].hyps {
        let hyp = &db.statements[h];
        if hyp.kind == StmtKind::Essential {
            emit(db, lib, task, nodes, b, *children.next()?, out)?;
        } else {
            let k = lemma.vars.iter().position(|&v| v == hyp.expr[1])? as u32;
            let value = resolve(&Term::Meta(node.first_meta + k), b);
            lib.grammar.push_syntax_proof(&value, out);
        }
    }
    out.push(lemma.stmt);
    Some(())
}

/// Assertions a stored proof cites, ignoring syntax and hypotheses, with repeats.
#[must_use]
pub fn cited_assertions(db: &Database, stmt: usize) -> Vec<usize> {
    let logical = db.symbol("|-");
    let steps = decode(db, stmt).unwrap_or_default();
    steps
        .into_iter()
        .filter_map(|s| match s {
            Step::Cite(i) => Some(i),
            _ => None,
        })
        .filter(|&i| {
            let st = &db.statements[i];
            Some(st.expr[0]) == logical && matches!(st.kind, StmtKind::Axiom | StmtKind::Theorem)
        })
        .collect()
}
