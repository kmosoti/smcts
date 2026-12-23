# Phase 2 Preregistered Experiments and Wave Plan

Status: **Preregistered before execution.** Baseline references come from `develop@1b57b26` (`EXP-2026-12-23-011` through `EXP-2026-12-23-018`). Phase 1-C code and verifier oracles (`PR #46`, `develop@ef68f0e`) merged while this draft was in review; its empirical evaluation numbers will be appended to the Phase 2 baseline record once run and logged.

No experiment in Phase 2 runs until the user signs off on the peer-review bundle and Wave 2.0 begins.

## Preregistered Experiments (`X1`–`X7`)

Each experiment names its control, primary metric, and falsification condition. Statistical tests use `(env, seed)` cluster bootstrap (`B >= 2000`, target budget fixed per testbed) with active-only Holm-Bonferroni correction (`alpha = 0.05`).

| ID | Question | Control | Primary Metric | Proven Wrong If |
|---|---|---|---|---|
| **X1** Predicate CEGAR | Does a learned `(z, a)` predicate head make CEGAR active and fix `A3 < B0` on Crafter? | `24D` PCA state-box CEGAR (`1b57b26`) | `cegar_splits > 0` and paired `delta_solve(A3 - B0)` on Crafter | `cegar_splits == 0`, **or** upper 95% CI bound of `A3 - B0` is `< 0.0` |
| **X2** Causal Faithfulness | Do logged predicate bits actually drive chosen actions instead of acting as decorative labels? | Random bit flips of equal Hamming weight | Action-flip rate and direction match under forced single-bit intervention (for example, flipping `facing_blocked`) | Intervening on a predicate bit fails to move action probability in the direction implied by its verifier meaning relative to random flips |
| **X3** Lifelong Memory | Does persisting `R-` proofs and verified skills across episodes speed up later maps drawn from the same rules? | Memory wiped at every episode boundary | Slope of steps-to-solve vs. episode index across sequential fresh maps | Steps-to-solve does not drop (95% CI upper bound `>= 0` slope) as episode count grows |
| **X4** Search vs. Size | Can parallel CPU search and persistent memory substitute for neural parameter count? | `3 x 4 x 2` grid: `{1M, 5M, 20M}` params × `{1, 4, 16, 31}` CPU threads × memory `{off, on}` (headline claims also reported at `g15-01` scale `<= 16` threads, `<= 4 GiB` VRAM) | Solve rate and verified-steps-per-second across compute tiers | No grid cell exists where a `1M` or `5M` model with search + memory beats the `20M` model without them |
| **X5** Sleep Distillation | Do offline sleep cycles trained on newly verified traces improve the no-search policy? | Frozen checkpoint with no sleep distillation | No-search solve rate across `2–3` sequential sleep cycles on held-out maps | No-search solve rate fails to improve over `2–3` sleep cycles (95% CI includes `<= 0`) |
| **X6** Ensemble Uncertainty | Does disagreement among `M >= 3` predictor heads sharing one encoder predict verifier rejection? | Single predictor head (and unaligned multi-encoder baseline `EM-008`) | AUROC predicting verifier rejection and neural evals saved when gating rollouts | Disagreement AUROC `<= 0.70`, **or** disagreement-gated rollouts save zero predictor evaluations at equal solve rate |
| **X7** Skills / Macros | Do verified macros mined into RAM close the step-efficiency gap to `ORACLE`? | Single-step primitive actions only | Ratio `mean_steps(agent) / mean_steps(ORACLE)` on solved tasks | Steps stay above `2.0x` `ORACLE`'s mean steps (`71+` steps on current Crafter where `ORACLE = 35.5`) |

## Frontier Testbeds

Both Phase 1-B testbeds are saturated or near-saturated (`t9` masked Zendo `192/192` in `10.8` steps; `t9` Crafter `GW=48/48`, `WT=48/48`, `WP=45/48`). Phase 2 adds three harder testbeds under the same deterministic verifier contract:

1. **Zendo-XL.** Compositional grammar combining `2–3` clauses over attributes, counts, and relations (`10^4` to `10^6` rules). Full enumeration over all rules is infeasible, so the planner must propose hypotheses, test koans, and refine predicate clauses online (`X1`, `X2`, `X3`).
2. **Crafter-Deep.** Full tech tree through diamond with partial observability and active hunger/thirst pressure, creating `40+` step dependency chains and irreversible resource tradeoffs (`X3`, `X4`, `X5`, `X7`).
3. **Dialogue-Constraints.** Multi-turn text benchmark targeting the conversational goal. Over several turns, a user states constraints, revises earlier constraints, and asks for a concrete plan; a deterministic verifier checks consistency. `R+` holds committed facts, `R-` holds refuted claims and revoked constraints, and predicate splitting refines overloaded concepts mid-dialogue (`X1`, `X2`, `X3`, `X5`).

## Execution Waves and Exit Gates

| Wave | Scope | Exit Gate to Advance |
|---|---|---|
| **2.0** Instrument First | Per-step decision traces (goal, bans, top-3 plans + score terms, elimination reason, symbolic override + outcome, predicate bits, milestone, 6-counter CEGAR funnel). `FabricO11y` fixes: segment compaction, batched pooled SDK writes, `spindle_lag` + `last_spindle_error` in `fabric doctor`, `g15-01` Spindle binary aligned with `fedora-blade`. | Re-running sealed `700..747` explains `A3 < B0` (`163` vs `195`) and `cegar_splits == 0.0` purely from logged traces, with zero ad-hoc Python autopsies |
| **2.1** Predicate Head + CEGAR | Train `P(z, a) -> {0, 1}^K` (`K = 16..32`), rewire `smcts-bridge` and `smcts-core` for predicate splits and `(predicate_signature, action)` `R-` keys; run `X1` and `X2` on dev `900..947`. | `X1` is not falsified (`cegar_splits > 0` and CI upper bound of `A3 - B0 >= 0`) |
| **2.2** Memory Tiers | Add RAM verified skill/macro library and NVMe persistent store across episodes; run `X3` and `X7` on dev `900..947`. | Steps-to-solve decreases across sequential episodes on `X3` |
| **2.3** Parallel Search + GPU Residency | Coalesced multi-threaded CPU tree search, batched GPU requests, on-device rollout loop (`z_0..z_H` kept in VRAM); run `X4` grid (`{1M, 5M, 20M} x {1, 4, 16, 31}` threads × memory `{off, on}`). | Solve rate increases with CPU thread count on at least one model size |
| **2.4** Sleep Loop + Shared Ensemble | Offline expert iteration from verified traces (`X5`) and shared-encoder `K`-head predictor ensemble (`X6`). | No-search policy improves over baseline across sleep cycles (`X5`) |
| **2.5** Frontier Testbeds + Sealed Run | Evaluate frozen winning configs once on `Zendo-XL`, `Crafter-Deep`, and `Dialogue-Constraints` using untouched sealed seeds `1000..1047`; append immutable ledger rows, upload to Hugging Face, and package `< 20 MB` review bundles. | Every `X1`–`X7` verdict recorded as `supported`, `falsified`, or `inconclusive` |

## Seed Partitions (Zero Reuse)

- **Retired (never reuse):** Phase 0/1/1-A (`0..347`, `20000..20335`), Phase 1-A.2 (`30000..30543`, dev `400..447`, sealed `500..547`), Phase 1-B (`40000..42943`, sealed `700..747`).
- **Reserved by Phase 1-C (`PR #46`, `ef68f0e`):** harvest `50000..59999`, sealed confirmation `800..847` (do not reuse for Phase 2).
- **Phase 2 harvest:** `base_seed >= 60000` (disjoint train, validation, and `D_cal` ranges recorded in `manifest.json`).
- **Phase 2 dev / selection:** `900..947` (`48` maps per domain).
- **Phase 2 sealed confirmation (one-shot):** `1000..1047` (`48` untouched maps per domain).

## Compute Routing and Quota Constraints

- **GPU training:** Colab (`3,853.83 CU` remaining as of `EXP-2026-12-23-016`) as primary lane; GCP Spot `L4` as a secondary lane once global GPU quota (`GPUS_ALL_REGIONS`) is raised from `0` to `2`.
- **CPU farming and `X4` sweeps:** Ephemeral GCP Spot VMs within project `moiric` quota (currently `CPUS_ALL_REGIONS = 32`, `31` free with `nomos-hub-01` running; requesting `128` for wider `X4` sweeps) and the `$40/month` credit envelope (`~$30.86` remaining).
- **Edge inference and headline verification:** `g15-01-wired` (`RTX 3050 Ti`, `4 GiB` VRAM, `EXIT`-trapped clock/EPP/VRAM=`0 MiB` hygiene).

## Epistemic Note on Phase 1-C

At the time this draft was finalized, DeepCoder's Phase 1-C code and verifier PR (`PR #46`, `develop@ef68f0e`) had just merged with fixes for `EM-012` (`--target-anchor none`), `EM-013` (`CrafterStateKey`, softened hint boost, removing state-cell self-locks), live outcome-cell CEGAR (`core_loop.rs` + `refute_loop.rs`), rare-action policy weighting, and late-tech DAgger harvest. Its empirical evaluation runs are not yet recorded in `ledger.jsonl` and will be appended as a Phase 2 baseline addendum rather than editing historical rows. Note also that `PR #46` reserved `800..847` as its untouched sealed holdout, so Phase 2 partitions shift to harvest `>= 60000`, dev `900..947`, and sealed `1000..1047`.

## Addendum: Candidate Testbed and Review

Added after the draft above; no hypothesis, threshold, wave gate, or seed partition is changed.

- The external review is recorded in [phase2-peer-review.md](phase2-peer-review.md).
- A fourth candidate testbed, Metamath propositional logic, is specified with its own acceptance gates in [phase2-metamath-testbed.md](phase2-metamath-testbed.md). It joins the `X1`-`X7` testbeds only by a later explicit amendment.
