# Delivery Sequence (`M0: Initiate`)

Phase 0 delivers `smcts` through seven GitHub Epics (`E1`–`E7`) and stacked `m0/<slice>` pull requests rebased linearly onto `develop`. Every behavior-changing slice freezes specification (`Trust-Boundary: specification`) and oracle tests (`Trust-Boundary: verifier`) before `[implementation]` commits land.

## Epic Overview

- **E1: Stratified Core Engine (`smcts-core`).** `R+`, `R-_core`, `R-_cache`, `R^pi`, Haas/Schubert explanatory frame clauses, `Exactness` meet, 1-UIP conflict analysis, `ChronoBT`, context-keyed `PhaseSaving`, `trybuild` write-isolation proofs, and `varisat` soundness oracle.
- **E2: Verifier and Crafter/Zendo Testbeds (`smcts-verifier`).** Single-core Crafter grid and tech-tree environment (`>= 10,000` steps per second, BALROG-compatible action set) and Zendo inductive koan/rule oracle with minimal distinguishing counterexample synthesis.
- **E3: Assurance and Grounding Bridge (`smcts-bridge`).** 24-dimensional `HyperCell` representation, Hybrid CEGAR (`D_max = 4`) concrete-vs-spurious classification and midpoint bisection, and distribution-free conformal quantile calibration (`delta_bar = delta / horizon`).
- **E4: Continuous Surrogate Planner (`smcts-jepa`).** Continuous `R^24` state embeddings for Crafter and Zendo, CEM trajectory optimizer with independent `predictor_step_evals` accounting, grounded `I5` energy vs. unanchored `D1` repulsion, and deterministic `splitmix64` `epsilon` blind-spot traps.
- **E5: Experiment Harness, `xtask`, and Phase 0 Pilot (`smcts-harness`).** `xtask` (`verify`, `arch`, `check-trust-boundary`, `verify-slice`, `soak`), CLI (`run`, `pilot`, `report`), 9-config ablation matrix (`B0`..`D2`), budget ladder `[64, 128, 256]`, paired bootstrap 95% CIs (`H0`–`H4`), and CPU-only GCP Spot pilot execution.
- **E6: `g15` Phase 1 Readiness and Gray-Area Closure.** Read-only `ssh g15` probe documented in `docs/g15-phase1-readiness.md` and closure of gray areas `G1`–`G10`, `G14`, and `G15` in `docs/adr/0002-phase0-gray-areas.md`.
- **E7: Phase 1 Neural JEPA and Conversational Grounding (`Backlog`).** Deferred until Phase 0 pilot falsification or confirmation completes; targets `500` Colab Compute Units and `g15-01` CUDA `sm_86`.

## Stacked `m0/<slice>` PR Cadence and DAG

```text
m0/01-scaffold-governance (M1: E6 baseline, xtask, docs, main/develop)
   ├──▶ m0/02-core-engine (M2: E1 smcts-core + varisat/trybuild/proptest)
   └──▶ m0/03-testbeds-and-jepa (M3: E2 smcts-verifier + E4 smcts-jepa)
            │
            ▼
       m0/04-bridge-and-harness (M4: E3 smcts-bridge + E5 smcts-harness)
            │
            ▼
       m0/05-gcp-pilot-and-readiness (M5: CPU Spot soak + pilot + report)
```

All pull requests target `develop`, undergo `cargo xtask verify` on `ubuntu-latest`, and remain open for `@kmosoti` review without self-merging.

## Phase 0 Exit Criteria

1. `cargo xtask verify` and `PROPTEST_CASES=10000 cargo xtask soak` pass cleanly on a CPU-only GCP Spot VM with zero `varisat` core soundness failures and zero `<= 350` LOC violations.
2. `smcts pilot` and `smcts report` produce JSONL receipts and paired bootstrap 95% CIs classifying `H0` (`100%` sanity solve rate at `epsilon = 0`) and `H1`–`H4` per `epsilon in {0, 0.01, 0.03, 0.1}`.
3. Ephemeral Spot VM and disks are deleted (`0` orphans) within the `$30` Phase 0 GCP cap and `$1.33/day` `nomos-ctl` ledger limit, leaving all `500` Colab Compute Units untouched.
