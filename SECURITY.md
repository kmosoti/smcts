# Security Policy

## Scope and Trust Boundaries

1. **Zero-secret state machine and telemetry:** Raw API keys, OAuth tokens, and cloud credentials never enter `smcts-core`, `smcts-bridge`, `smcts-verifier`, `smcts-jepa`, `smcts-harness`, or `runs/` JSONL artifacts.
2. **Two-room oracle integrity:** Specification (`docs/`) and verifier (`xtask/`, `verification/`, `crates/*/tests/`, manifests) commits are strictly separated from `[implementation]` (`crates/*/src/`) commits and protected by `CODEOWNERS` review (`* @kmosoti`).
3. **Memory safety:** `unsafe_code` is denied workspace-wide, forbidden via `#![forbid(unsafe_code)]` in `smcts-core` and `smcts-bridge`, and disallowed across all Phase 0 crates and `xtask` by `cargo xtask arch`.

## Reporting a Vulnerability

Please report suspected vulnerabilities privately to `@kmosoti` via GitHub Security Advisories (`Security -> Advisories -> Report a vulnerability`) rather than opening a public issue.
