# ADR 0001: Linear Rebase-Only Merges and Two-Room Frozen-Proof Governance

- **Status:** Accepted
- **Date:** 2026-12-21
- **Scope:** Repository merge policy, commit trust-boundary declarations, file size limits, and two-room verification in `smcts`

## Decision Question

How should `smcts` prevent solver or harness implementations from quietly weakening specification claims, `varisat` soundness checks, or hypothesis thresholds while keeping Phase 0 stacked PRs auditable?

## Decision

`smcts` enforces **linear rebase-only merges** (`required_linear_history = true`, squash merges and merge commits disabled) on `develop` and `main`, paired with per-commit `Trust-Boundary:` trailers verified by `cargo xtask check-trust-boundary`:

1. **Per-commit boundary separation.** Every commit touches at most one trust domain:
   - `Trust-Boundary: specification` covers `docs/**`.
   - `Trust-Boundary: verifier` covers `xtask/`, `verification/`, `crates/*/tests/`, `.github/`, `.cargo/`, `Cargo.toml`, `Cargo.lock`, `crates/*/Cargo.toml`, and `rust-toolchain.toml`.
   - `Trust-Boundary: escape-hatch` is required whenever a commit introduces any banned weakening pattern (`#[ignore`, `--skip`, `allow(clippy::unwrap_used`, `allow(unsafe_code`, and related guards) outside exempt policy/scanner files.
   - Implementation commits touch only `crates/*/src/` and carry no oracle trailer.
2. **Why squash-merge is rejected.** Squashing a stacked branch collapses specification, verifier, and implementation commits into one message, destroying per-commit oracle provenance and failing `check-trust-boundary` with `MIXED [mixed-oracle-and-implementation]`.
3. **File size ceiling.** Every `.rs` file under `crates/` and `xtask/` is capped at `<= 350` physical lines by `cargo xtask arch` so core CDCL, frame, and bridge modules remain reviewable without hidden complexity.

## Consequences

- GitHub repository settings on `kmosoti/smcts` set `allow_rebase_merge = true`, `allow_squash_merge = false`, and `allow_merge_commit = false`.
- `main` branch protection enforces `ci`, linear history, `CODEOWNERS` approval (`* @kmosoti`), and `enforce_admins = true`.
- Stacked `m0/<slice>` PRs target `develop` and stay open for `@kmosoti` review without self-merging.
