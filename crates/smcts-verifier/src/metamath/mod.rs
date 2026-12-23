//! Metamath world: a proof kernel, the propositional fragment as a search environment, and
//! truth-table refutations. See `docs/experiments/phase2-metamath-testbed.md`.

pub mod db;
pub mod formula;
pub mod goal;
pub mod kernel;
pub mod replay;
pub mod semantics;
mod tokens;
mod unify;

pub use db::{Database, DbError, StmtKind, Sym};
pub use formula::{Grammar, Term};
pub use goal::{Action, Library, State, Task, Transition};
pub use kernel::{ProofViolation, Step};
pub use replay::{build_proof, cited_assertions};
pub use semantics::{Countermodel, Verdict};
