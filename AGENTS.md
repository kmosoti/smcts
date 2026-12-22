# `smcts` Agent Entry Point

`smcts` is a Rust `1.100.1` (Edition 2024) Sans-I/O neuro-symbolic prototype (`0.1.0`, zero ML weights in Phase 0) implementing a Stratified Model-Constructing Transition System across five crates.

## Authoritative References

- Research synthesis: [docs/research/00-stratified-2ra-theory.md](docs/research/00-stratified-2ra-theory.md)
- Architecture & crate contracts: [docs/architecture/01-sans-io-architecture.md](docs/architecture/01-sans-io-architecture.md)
- Delivery sequence (`E1`–`E7`): [docs/architecture/02-delivery-sequence.md](docs/architecture/02-delivery-sequence.md)
- Preregistered hypotheses: [docs/experiments/hypotheses.md](docs/experiments/hypotheses.md)
- Scientific experiment ledger: [docs/experiments/LEDGER.md](docs/experiments/LEDGER.md) & [docs/experiments/ledger.jsonl](docs/experiments/ledger.jsonl) (paired with Hugging Face `kmosoti/smcts-jepa` & `datasets/kmosoti/smcts-datasets`)
- Linear rebase & Frozen-Proof ADR: [docs/adr/0001-linear-rebase-frozen-proof.md](docs/adr/0001-linear-rebase-frozen-proof.md)
- Branching & contribution rules: [CONTRIBUTING.md](CONTRIBUTING.md)

## Non-Negotiable Invariants

1. **Inward & leaf crate graph.** `smcts-core` (`#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, zero non-dev deps), `smcts-verifier` (zero workspace deps), and `smcts-jepa` (zero workspace deps) are leaves. `smcts-bridge` (`#![forbid(unsafe_code)]`) depends only on `smcts-core`. `smcts-harness` wires all four. Zero runtime dependencies on `xtask`, `Acumen`, or `barb`.
2. **File size ceiling.** Every `.rs` file in `crates/` (`src/` and `tests/`) and `xtask/` MUST stay `<= 350` physical lines.
3. **Zero `HashMap` / `HashSet` iteration.** Use `BTreeMap`, `BTreeSet`, or variable-indexed `Vec`, plus seeded `ChaCha8Rng` for determinism.
4. **Workspace `unsafe` ban.** Workspace sets `unsafe_code = "deny"`; `smcts-core` and `smcts-bridge` set `#![forbid(unsafe_code)]`; `cargo xtask arch` forbids `unsafe` syntax and `allow(unsafe_code)` across `crates/` and `xtask/`.
5. **Frozen-Proof linear rebase discipline.** Never squash-merge. Separate `Trust-Boundary: specification`, `Trust-Boundary: verifier`, `Trust-Boundary: escape-hatch`, and `[implementation]` commits; verify via `cargo xtask verify-slice`.
6. **Compute routing.** Run Phase 0 heavy builds, `PROPTEST_CASES=10000 cargo xtask soak`, and `smcts pilot` on an ephemeral CPU-only GCP Spot VM (`c3d-standard-8` or `e2-standard-8` fallback), leaving `500` Colab CU untouched for Phase 1 (`E7`).
7. **Append-only experiment ledger.** Every experimental run (including failed or confounded diagnostics) must append an immutable record with exact `git_sha`, SHA-256 artifact digests, and paired Hugging Face / Drive references to `docs/experiments/ledger.jsonl`, enforced in CI by `cargo xtask ledger-check`.
