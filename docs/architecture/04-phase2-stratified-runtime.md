# Phase 2 Stratified Runtime Architecture

Status: **Proposed specification (not yet executed).** Baseline numbers come from merged `develop@1b57b26` (`EXP-2026-12-23-011` through `EXP-2026-12-23-018`). Phase 1-C code and verifier oracles (`PR #46`, `develop@ef68f0e`) merged while this draft was in review; its empirical evaluation runs are not yet recorded in `ledger.jsonl` and will be appended as a baseline addendum once completed.

## Thesis

A small neural core (`1M` to `20M` parameters) paired with a non-neural Rust harness that uses CPU search, RAM working memory, and NVMe long-term memory should beat a larger standalone network (`20M` parameters with neither search nor persistent memory) on long-horizon verified tasks. Phase 2 is structured so experiments can prove this claim false.

In Phase 1-B, a `1.55M`-parameter world model (`t9`, sealed maps `700..747`) reached `195/288` (`67.7%`) on Crafter and `192/192` (`100.0%`, `10.8` steps) on masked hidden-counterexample Zendo, while `ORACLE` solved `288/288` Crafter tasks in `35.5` steps (`2.8x` fewer steps than `t9`'s `99.2`). Three structural limits remain:

1. **State-only bans and dormant Counterexample-Guided Abstraction Refinement (CEGAR).** `A3` trailed `B0` on `t9` Crafter (`163/288` versus `195/288`, `p_holm = 0.0060`) and `cegar_splits` stayed `0.0` across every configuration. A `0.10`-radius hypercube in `24` PCA dimensions has volume `0.2^24 = 1.6e-17`, and unsupervised PCA prioritizes coordinate variance rather than failure boundaries.
2. **Episode-local amnesia and transfer bottlenecks.** `smcts-harness` clears `R+`, `R-`, and `R^\pi` at the end of every episode, and `92.7%` to `96.3%` of evaluation wall time sits inside synchronous `infer_ms` host-device calls rather than batch-coalesced search or GPU-resident rollouts.
3. **Opaque inner ranking.** `pilot.jsonl` records episode-end counters (`solved`, `steps`, `cegar_splits`, `core_clauses`), not the per-step decision trace explaining which score term eliminated runner-up plans or whether a symbolic rule overrode the network.

## Five-Tier Physical Layout

| Tier | Physical Job | New Mechanism in Phase 2 |
|---|---|---|
| **GPU VRAM** (`<= 4 GiB` on `g15-01`, `1M–20M` params) | Batched latent intuition and transition rollouts | Keeps `z_t` resident on device across horizon steps (`t = 0..H`) to cut host-device round-trips. Adds a **predicate head** `P(z, a) -> {0, 1}^K` (`K = 16..32` bits) trained on verifier violation causes (`BlockedTile`, `MissingIngredient`, `NoStation`, `RuleContradiction`), plus a **shared-encoder ensemble** of `M >= 3` predictor heads operating in a single frozen `R^d` frame to eliminate `EM-008` rotation mismatch. |
| **Multi-Core CPU** (`16–31` threads) | Symbolic SAT core, deterministic verifiers, and parallel tree search | Replaces `24D` state-box CEGAR with **predicate splitting**: on a spurious conflict, choose the predicate bit `b_j` with highest positive/negative witness separation and split cell `C` into `C ∧ b_j` and `C ∧ ¬b_j`. Keys `R-` clauses on `(predicate_signature, action)` rather than state alone so bottleneck tiles (workbenches, stone veins) stay reachable for valid actions. Runs parallel tree search that coalesces latent queries into large GPU batches. |
| **System RAM** (`8–64 GiB`) | Hot working memory and case-based lookup | Holds a verified skill/macro library mined from accepted traces (for example, navigate to nearest tree and chop twice) and an index of learned exception clauses keyed by predicate signature, checked in microseconds before invoking GPU rollouts. |
| **NVMe Storage** | Persistent episodic store and sleep consolidation | Persists verified skills, exception clauses, and failure proofs across episodes and sessions in a local store alongside `FabricO11y` Parquet logs. An offline sleep loop converts newly verified traces into supervised/expert-iteration shards for retraining the neural heads without search. |
| **Observability** (`FabricO11y` Spindle) | Per-step decision audit trail | Streams structured decision records per step: active `R+` goal, active `R-` bans, top-3 candidate plans with decomposed score terms (`e_prior`, `e_repulse`, `value`, `reward`, `policy_prior`, `feas_pen`), eliminating term for each loser, symbolic override flag plus outcome, active predicate bits, highest milestone reached, and a 6-stage CEGAR attempt funnel. |

## Dataflow Across Tiers

```mermaid
flowchart LR
    OBS["Env / Dialogue State"] --> ENC["GPU: Shared Encoder + Predicate Head P(z,a)"]
    ENC --> RAM["RAM: Skill & Exception Lookup"]
    RAM --> CPU["CPU: Parallel Search + SAT Core (R+, R-, Rpi)"]
    CPU -->|"Coalesced Batch"| PRED["GPU: K-Head Predictor Ensemble + V(z,g)"]
    PRED -->|"On-Device Rollout"| CPU
    CPU --> VER["CPU: Deterministic Verifier"]
    VER -->|"Verified / Refuted"| CPU
    VER -->|"Predicate Split / Exception"| NVME["NVMe: Persistent Store + FabricO11y"]
    NVME -->|"Sleep Distillation"| ENC
```

## Non-Negotiable Boundaries and Guardrails

- **Verifier owns truth.** `smcts-verifier` alone mints `Verified` and `Refuted` certificates. The predicate head `P(z, a)`, value critic `V(z, g)`, and ensemble disagreement head are strictly advisory: a wrong bit causes a shallower split or extra search, never an unsound proof.
- **Pure-Rust Sans-I/O core.** `smcts-core` stays `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`, with zero tensors, zero ML crates, and zero OS I/O. Predicate bits enter `smcts-core` as interned `Lit` atoms.
- **Target hardware anchor.** Offline farming, training, and wide search-scaling sweeps may use Colab or GCP Spot capacity, but every headline claim must also be reported at `g15-01` edge scale (`<= 16` CPU threads, `<= 4 GiB` VRAM, `0 MiB` residual VRAM on exit).
- **Failure-scoped `R-` keys.** Negative exclusion clauses in Crafter-class and dialogue-class domains bind to `(predicate_signature, action)` or `(clause_signature, tool_call)`. State-only `ExclusionBox` repulsion is kept only as a control baseline (`X1`).

## How This Maps to the Long-Term Conversational Model

The three Phase 2 testbeds keep the same Rust hexagonal boundary (`smcts-core`, `smcts-bridge`, `smcts-verifier`, `smcts-jepa`, `smcts-harness`) so mechanisms transfer to conversational planning without rewriting the solver:

- `R+` tracks committed user goals, accepted facts, and active tool-call preconditions across turns.
- `R-` masks already-refuted claims, contradicted constraints, and disallowed tool calls before sampling.
- Predicate splitting refines coarse concepts online when a verifier or user corrects an edge case (for example, splitting `"edit file"` into `"edit file inside workspace"` versus `"edit file touching protected spec"`).
- Persistent NVMe memory plus offline sleep distillation turns verified multi-turn resolutions into single-pass policy priors that require less tree search.
