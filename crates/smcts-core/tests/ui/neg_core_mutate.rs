use smcts_core::registers::NegativeCore;
use smcts_core::types::{Clause, Exactness, Lit, VarId};

fn main() {
    let mut core = NegativeCore::new();
    let clause = Clause::with_exactness(vec![Lit::pos(VarId(0))], 1, Exactness::Proved, 0);
    let _ = core.push_proved(&smcts_core::machine::CoreWriteCap(()), clause);
    let _ = core.clauses.len();
    let _ = core.clause_records.len();
}
