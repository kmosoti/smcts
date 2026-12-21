## Change Scope

State the architectural change, specification update, or implementation contract in this pull request.

## Trust-Boundary & Complexity

- **Trust-Boundary commits:** Confirm that `specification`, `verifier`, `escape-hatch`, and `implementation` commits are strictly separated and linear-rebased (no squash).
- **Time complexity:** State worst-case and amortized bounds over concrete dimensions (for example, horizon `H`, fluents `F`, actions `A`, latent dimension `D`, budget `B`), or `N/A (documentation-only)`.
- **Space complexity:** State worst-case arena/trail/cache bounds and eviction behavior, or `N/A (documentation-only)`.

## Boundary and Invariant Checks

- [ ] **Crate graph & leaf isolation preserved**: `smcts-core` (`#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, 0 non-dev deps), `smcts-verifier`, and `smcts-jepa` are leaves; `smcts-bridge` depends only on `smcts-core`.
- [ ] **File size & determinism preserved**: Every `.rs` file is `<= 350` LOC; zero `HashMap`/`HashSet` iteration; deterministic `ChaCha8Rng` seeding.
- [ ] **Unsafe ban preserved**: Zero `unsafe` syntax or `allow(unsafe_code)` across `crates/` and `xtask/`.
- [ ] **Honest evidence recorded**: Commands executed, exit statuses, and exact scope are documented.

## Verification Output

```text
# Paste exact commands run and observed results here.
```

## Licensing

By submitting this pull request, you agree that your contributions are licensed under the [Apache License, Version 2.0](LICENSE).
