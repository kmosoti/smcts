# ADR 0003: Phase 0 Emergent Findings and Phase 1 Neural JEPA Contract

- **Status:** Accepted
- **Date:** 2026-12-21
- **Scope:** Empirical discoveries from the `5,184`-episode Phase 0 pilot (`develop@fede1d39`) and architectural guardrails for Phase 1 (`M1` / Epic `E7`)

## Context

Phase 0 (`smcts` `0.1.0`, zero neural weights) passed all workspace, `PROPTEST_CASES=10000` soak, `varisat` soundness (`0` unsound or budget-tainted core clauses), and `5,184`-episode CPU-only GCP Spot pilot gates (`smcts-p0-gate1-r3`, `c3d-standard-16-lssd`, `243s`, `~$0.0136`, `0` Colab CU spent). Crafter single-core throughput measured `1,936,951.7 steps/s`.

Analyzing the full `5,184`-episode JSONL dataset (`8` tasks by `9` configs by `4` `epsilon` levels by `6` seeds by `3` budgets) surfaced four structural phenomena that refine both the Stratified 2RA / SMCTS theory and the Phase 1 neural JEPA design.

## Four Phase 0 Emergent Findings

### 1. Non-Chronological Backjumping (`A2`) Compute Inversion Under World-Model Error
In pure SAT, unwinding unassigned decisions between conflict level `c` and jump level `j` costs nanoseconds. In a continuous world-model planner, popping frames off `R+` discards verified multi-step rollouts that must be re-simulated from scratch. Across the `5,184`-episode sweep, textbook non-chronological 1-UIP backjumping (`A2`) degraded monotonically as `epsilon` increased:

| Error `epsilon` | `B1` (`R+` only) | `A1` (Append-only `R-`) | `A2` (Non-chrono 1-UIP) | `A3` (`ChronoBT` + `PhaseSaving`) |
|---|---:|---:|---:|---:|
| `0.00` | `560` evals | `604` evals | `560` evals | **`560` evals** |
| `0.01` | `689` evals | `745` evals | `822` evals | **`641` evals** |
| `0.03` | `894` evals | `1,038` evals | `1,138` evals | **`778` evals** |
| `0.10` | `971` evals | `1,135` evals | `1,334` evals | **`831` evals** |

At `epsilon = 0.10`, naive `A2` burned `37%` more predictor evaluations than memoryless `B1` (`1,334` vs. `971`). Pairing `1-UIP` learning with `ChronoBT` and context-keyed `PhaseSaving` (`A3`) turned that penalty into a `14.4%` net savings over `B1` and a `37.7%` savings over `A2`. **Consequence:** Phase 1 and future conversational planners must treat chronological retention and segment phase-saving as mandatory whenever conflict learning drives an expensive neural proposer.

### 2. Safety-vs-Completability Pareto Frontier in `H4` (`D1` vs. `D2`)
Unanchored repulsion (`D1`) achieved the highest overall solve rate (`93.2%`, `537/576`), ahead of grounded `D2` (`87.8%`, `506/576`), driven by hard Crafter tech-tree tasks (`IronPickaxe`: `55.6%` vs. `40.3%`; `StonePickaxe`: `97.2%` vs. `80.6%`). Yet `D1` incurred `3.9x` more out-of-distribution leaps on `IronPickaxe` (`10.44` vs. `2.69` OOD events per episode). Because the Phase 0 deterministic verifier is nearly free (`1.94M steps/s`), `D1` could brute-force the verifier with off-manifold proposals while `D2`'s fixed conformal margin pinched narrow valid corridors.

**Consequence:** Grounded repulsion (`I5`) is a tunable **safety-vs-completability Pareto frontier**, not a free lunch. When verification is expensive (physical actuation, compiler suites, or human conversation), `D1`'s OOD rate is unacceptable. Phase 1 introduces a budget-annealed conformal radius schedule (`ConformalSchedule`) and an option to anchor `E_prior` locally to the active clamped subgoal `z_clamp` so valid narrow corridors stay navigable without dropping the positive manifold prior (`lambda_prior > 0`).

### 3. Hybrid CEGAR Abstraction Fragmentation (`C2` vs. `C1`)
Enabling CEGAR splits (`C2`, `D_max = 4`) on engineered `R^24` coordinates yielded no solve-rate advantage over `C1` (`D_max = 0`: `75.7%` vs. `77.1%` on Crafter; 95% CIs spanning `0.0` at every `epsilon`) while increasing permanent core clauses (`3.95 -> 6.73`), OOD events (`0.33 -> 1.50`), and Crafter evaluations (`986 -> 1,207`). Splitting on a single feasible + single infeasible witness fragmented clean cells into many small exclusion boxes.

**Consequence:** Phase 1 retains CEGAR behind a **hysteresis policy** (`CegarPolicy { min_pos_witnesses >= 2, min_neg_witnesses >= 2, min_separation_ratio }`) so bisection fires only when learned neural latents genuinely entangle feasible and infeasible trajectories.

### 4. Symbolic-to-Neural Compute Ratio (`0.23 ms` per Episode)
The `#![no_std]` symbolic engine (`R+`, `R-_core`, `R-_cache`, `R^pi`, Haas/Schubert frames, `ChronoBT`, CEGAR, conformal bounds) averaged `230 us` (`0.23 ms`) of CPU time per Crafter episode and `30 us` per Zendo episode—`100x` to `1,000x` cheaper than batched neural JEPA rollouts on edge GPUs.

## Phase 1 (`M1` / Epic `E7`) Architectural Decisions

1. **Zero core coupling.** `smcts-core` (`#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`) and `smcts-verifier` remain free of ML crates. The learned JEPA world model lives strictly behind optional Cargo features (`neural-burn`, `neural-cuda`) inside `smcts-jepa`, preserving fast default CPU CI on `ubuntu-latest`.
2. **Compact LeWM / SIGReg neural JEPA (`~2M-5M` params).** Encode Crafter and Zendo observations into a `64`-dimensional latent vector (`z in R^64`, regularized by Epps-Pulley 1D random-projection SIGReg toward `N(0, I_64)`) plus a `4`-dimensional progression readout `theta_t`, paired with an action-conditioned residual predictor `P_phi(z_t, a_t) -> z_{t+1}` and a calibrated orthogonal projection `R^64 -> R^24` into `smcts-bridge` `CELL_DIM = 24`.
3. **Strict split custody.** `smcts harvest` runs on CPU-only GCP Spot (`<= $30` budget, `nomos-ctl budget` `<= $1.33/day`) to emit deterministic `train.jsonl`, `val.jsonl`, and sealed `d_cal.jsonl` shards with SHA-256 `manifest.json`. `d_cal` is never read during gradient updates; it calibrates split-conformal `q_hat` and measures empirical `||z||_2` normality (`G12`) after training freezes.
4. **Compute & hardware routing.**
   - **Training (`<= 500` Colab CU):** Built locally with rootless `youki` (`0 CU`, `GLIBC <= 2.39` ABI gate) via `/home/kmosoti/Development/colab-rust-ml` (`colab-rs`) and executed on an ephemeral Colab GPU (`L4` or `A100`) with zero-leak teardown (`Active assignments: 0`).
   - **Edge inference (`g15-01`):** Deployed to `g15-01` (`RTX 3050 Ti`, `4 GiB` VRAM, CUDA `13.5` `sm_86`, `glibc 2.44`) targeting unthrottled `FP16 -> FP16` / `INT8` kernels, `1350 MHz` GPU clock lock, `amd-pstate-epp=performance`, and an `EXIT`-trapped lease verifying `0 MiB` idle VRAM.
5. **Phase 2 conversational pivot gate.** Generalization to discrete semantic / conversational belief states proceeds only after live neural `H1`–`H4` ablations on `g15-01` confirm that `R+` clamping, `ChronoBT` + `PhaseSaving`, hysteresis CEGAR, and annealed grounded `I5` repulsion hold under real learned neural error.
