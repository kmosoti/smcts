# Contributing to `smcts`

`smcts` uses colocated Jujutsu (`jj`) over Git, targets Rust `1.100.1` (`rust-toolchain.toml`), keeps Cargo version `0.1.0`, and is licensed under the [Apache License, Version 2.0](LICENSE).

## Linear Rebase & Frozen-Proof Workflow (`ADR-0001`)

`smcts` enforces **linear rebase-only merges** on `develop` and `main` (squash merges and merge commits disabled) so every commit retains its `Trust-Boundary:` trailer:

1. **Specification commits (`Trust-Boundary: specification`):** `docs/**` (research synthesis, architecture contracts, hypotheses, citations, ADRs, readiness logs).
2. **Verifier commits (`Trust-Boundary: verifier`):** `verification/**`, `crates/*/tests/`, `xtask/`, `.github/`, `.cargo/`, `Cargo.toml`, `Cargo.lock`, `crates/*/Cargo.toml`, and `rust-toolchain.toml`.
3. **Implementation commits (`[implementation]`):** Touch only `crates/*/src/`, ordered leaf-out (`smcts-core` -> `smcts-verifier` / `smcts-jepa` -> `smcts-bridge` -> `smcts-harness`), keeping every `.rs` file `<= 350` LOC.

Always pass `--no-pager` to `jj`:

```bash
jj --no-pager status
jj --no-pager new develop -m "scope: concise change"
```

## Required Local Checks

```bash
cargo fmt --all --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo xtask verify-slice

# or everything CI runs, in one command
cargo xtask verify
```
