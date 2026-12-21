# Sans-I/O Architecture

## Five-Crate Dependency Graph

`smcts` isolates its symbolic state machine, deterministic testbed verifiers, continuous surrogate planner, and geometric abstraction bridge inside five pure-Rust crates (Edition `2024`, Rust `1.100.1`, Cargo version `0.1.0`), plus `xtask` for verification gates:

```text
crates/smcts-core       (#![no_std] + alloc, #![forbid(unsafe_code)], 0 non-dev deps)
      ^
      |
crates/smcts-bridge     (#![forbid(unsafe_code)], deps: smcts-core only)
      ^
      |
crates/smcts-harness    (deps: smcts-core, smcts-bridge, smcts-verifier, smcts-jepa)
      ^           ^
      |           |
crates/smcts-verifier   crates/smcts-jepa   (0 workspace deps each)

xtask                   (0 workspace deps, 0 external deps)
```

Every `.rs` file in `crates/` (`src/` and `tests/`) and `xtask/` is capped at `350` physical lines. `HashMap` and `HashSet` are banned across the workspace in favor of `BTreeMap`, `BTreeSet`, and variable-indexed `Vec` so iteration order is deterministic across platforms.

## Sans-I/O State Machine Loop (`smcts-core`)

`smcts-core` never performs I/O, reads clocks, or calls floating-point transcendental functions. The outer coordinator in `smcts-harness` drives the machine through a pure `Directive` and `Observation` loop:

- **Control modes.** `Propose`, `Verify`, `Analyze`, `Refine`, and `Halt(HaltReason)` where `HaltReason` is `Solved`, `UnsatProved`, `BudgetExhausted`, or `StepLimit`.
- **Directives emitted by `smcts-core`.** `RequestRollout`, `RequestVerify`, `RequestRefine`, and `Done`.
- **Observations fed back to `smcts-core`.** `CandidateProposed`, `Verified`, `Refuted`, `BudgetTimeout`, and `RefinedCells`.

## Memory Registers and Algebraic Contracts

1. **`PositiveTrail` (`R+`).** Speculative trail of `TrailEntry { lit, level, implied_level, reason }` entries. Supports non-chronological backjumping and chronological backtracking (`ChronoBT`) with out-of-order decision levels and `PhaseSaving` keyed by `(start_hash, end_hash, context_hash)`. `R+` holds zero write authority over `R-_core`.
2. **`NegativeCore` (`R-_core`).** Strictly append-only join-semilattice inside private module `neg_core`. `NegativeCore::push_proved` requires a borrowed `CoreWriteCap` (instantiated only inside `machine.rs`) and internally enforces `Exactness::Proved` and `lbd <= 2`. Compile-fail `trybuild` tests verify external modules cannot mutate `NegativeCore`.
3. **`NegativeCache` (`R-_cache`).** Bounded clause store holding high-LBD search clauses (`lbd > 2`) and `Budget(u32)` rollout exclusions. Evicts on a strictly increasing `forget_interval` schedule (`I4`) and flushes `Budget(b)` entries with `b <= new_budget` on budget ladder escalation.
4. **`PredicateArena` and `ProvenanceDag` (`R^pi`).** Stores deterministic `AtomKind` (`Fluent(Stage, FluentId)`, `Action(Stage, ActionId)`, `Cell(CellId)`, `AuxMutex(Stage, u16)`) mappings and per-variable decision level, trail index, reason, and `Exactness`. `analyze_1uip` accepts immutable `&PredicateArena` and `&ProvenanceDag` references so conflict analysis can never invent unregistered literals lazily (`I3`).

## Haas/Schubert Explanatory Frame Encoding

Classical STRIPS encodings emit `O(T * F * A)` frame axioms across all `(stage, fluent, action)` triples. `FrameEncoder::encode_segment` uses Haas/Schubert explanatory frame clauses instead: for each persistent fluent `f` and stage `t`, it emits only two clauses restricted to actions `a` whose effects alter `f`:

- **Positive persistence.** `(!f_t | f_{t+1} | OR_{a: f in a.del} a_t)`.
- **Negative persistence.** `(f_t | !f_{t+1} | OR_{a: f in a.add} a_t)`.

All stage-indexed `(stage, fluent)`, `(stage, action)`, and mutex variables are eagerly registered in `PredicateArena` and `R^pi` during segment setup (`Verify-Push`), yielding `O(H * (F + sum(|pre| + |eff|) + A^2_mutex))` clauses without `O(T * F * A)` blowup.

## System Invariants `I1`–`I6`

| ID | Invariant | Verification Mechanism |
|---|---|---|
| `I1` | Non-falsification `R+ U R-_core U R-_cache != bot`; terminal entailment at `Halt(Solved)` | Unit propagation check per step + `varisat` oracle |
| `I2` | Unilateral preemption and `NegativeCore` write isolation (`CoreWriteCap`, `Proved`, `lbd <= 2`) | `trybuild` compile-fail + `varisat` soundness check |
| `I3` | Eager provenance completeness in `PredicateArena` and `R^pi` before `analyze_1uip` | Immutable signature + `proptest` soak |
| `I4` | Finite predicate base, `D_max = 4` CEGAR cap, increasing forget schedule, budget flush | `smcts-bridge` depth bound + `NegativeCache` tests |
| `I5` | Integrable energy `E_prior(z)` + bounded repulsive kernels + conformal quantile `q_hat` | `smcts-jepa` energy growth and OOD tests |
| `I6` | Chronological CDCL invariant `entry.level == max(lvl(antecedents))` across compaction + `PhaseSaving` | Out-of-order trail `proptest` soak |
