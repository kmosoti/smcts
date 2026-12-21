# ADR 0002: Phase 0 Gray-Area Resolutions (`G1`–`G10`, `G14`, `G15`)

- **Status:** Accepted
- **Date:** 2026-12-21
- **Scope:** Explicit formal, algorithmic, testbed, and compute decisions closing Phase 0 ambiguities

## Decision Matrix

| ID | Gray Area | Status | Concrete Resolution and Rationale |
|---|---|---|---|
| `G1` | Formalism naming (`2RA` vs. `SMCTS`) | Resolved | Retain `smcts` project lineage while formalizing the runtime as an SMCTS (`WSPDS` and `MCSat` hybrid) to avoid classical Two-Way Register Automaton undecidability. |
| `G2` | Non-falsification vs. terminal entailment | Resolved | Enforce `R+ U R-_core U R-_cache != bot` (`I1`) on every non-conflict step; require full entailment `R+ |= R- ^ G` only at `Halt(Solved)`. |
| `G3` | Append-only `R-` bloat and timeout trap | Resolved | Split `R-` into immutable `R-_core` (`Proved` + `LBD <= 2`) and bounded `R-_cache` with strictly increasing forget schedule and `Budget(u32)` clearing (`I4`). |
| `G4` | Backjumping vs. Chronological CDCL | Resolved | Implement `ChronoBT` (`A3`) with out-of-order decision levels and context-keyed `PhaseSaving`, ablated directly against non-chronological backjumping (`A2`) under `H2`. |
| `G5` | Lazy literal invention in 1-UIP (`I3`) | Resolved | Eagerly register all candidate segment fluents, actions, and cells in `PredicateArena` and `R^pi` at `Verify-Push`; `analyze_1uip` takes immutable `&PredicateArena`. |
| `G6` | Classical STRIPS `O(T * F * A)` frame blowup | Resolved | Emit Haas/Schubert explanatory frame clauses (two clauses per `(stage, fluent)` restricted to effecting actions), yielding `O(H * (F + A))` scaling per segment. |
| `G7` | Unbounded continuous exclusion termination | Resolved | Bound continuous CEGAR bisections to `D_max = 4` hyperrectangles (`I4`) over a finite predicate base in Phase 0. |
| `G8` | Unanchored repulsion OOD drift (`I5`) | Resolved | Anchor repulsive kernels with a quadratic positive manifold prior `E_prior(z)` and conformal safety margin `q_hat`; ablate `D1` vs. `D2` under `H4`. |
| `G9` | Surrogate world-model error realism (`epsilon`) | Resolved | Model `epsilon in {0, 0.01, 0.03, 0.1}` as deterministic `splitmix64`-hashed transition blind spots and false affordances rather than zero-mean Gaussian noise. |
| `G10` | Phase 0 testbeds vs. robotic TAMP | Resolved | Execute Phase 0 on pure-Rust single-core Crafter (`BALROG`-compatible) and Zendo (`>= 10k` steps per second); defer visual TAMP and conversational scaling to Phase 1+. |
| `G14` | Phase 0 compute routing and Colab preservation | Resolved | Run heavy Phase 0 builds, `PROPTEST_CASES=10000` soaks, and `smcts pilot` on CPU-only GCP Spot (`c3d-standard-8` or `e2-standard-8` fallback, `<= $30` / `$1.33/day`), keeping all `500` Colab Compute Units for `E7`. |
| `G15` | `g15-01` Phase 1 backend (`CUDA` vs. `Vulkan`) | Resolved | Read-only `ssh g15` probe confirmed `RTX 3050 Ti` (`sm_86`, `4 GiB` VRAM, CUDA `13.5`, `glibc 2.44`) while headless `vulkaninfo` fails on `VK_KHR_display`; Phase 1 targets CUDA `sm_86` or headless compute. |

## Consequences

- `smcts-core` never emits `O(T * F * A)` frame axioms or lazy literals during 1-UIP analysis.
- `smcts-jepa` never models `epsilon` solely as unbiased white noise; false affordances trigger real exploitation traps caught by `R-`.
- No Phase 0 workload attaches a GPU or spends Colab Compute Units.
