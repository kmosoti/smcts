# Preregistered Phase 0 Hypotheses and Ablation Protocol

## Experimental Matrix

Phase 0 evaluates nine configurations across two environments (Crafter tech-tree survival and Zendo inductive rule discovery), four deterministic surrogate error levels (`epsilon in {0.0, 0.01, 0.03, 0.1}`), and a three-step compute budget ladder (`[64, 128, 256]`):

| Config | `r_plus_clamping` | `r_minus_mode` | `backtrack_mode` | `phase_saving` | `cegar_d_max` | `energy_grounded` | `conformal_enabled` |
|---|---|---|---|---|---|---|---|
| `B0` | `false` | `none` | `none` | `false` | `0` | `true` | `false` |
| `B1` | `true` | `none` | `none` | `false` | `0` | `true` | `false` |
| `A1` | `true` | `append_only` | `chrono_bt` | `true` | `4` | `true` | `true` |
| `A2` | `true` | `two_tiered` | `non_chrono` | `true` | `4` | `true` | `true` |
| `A3` | `true` | `two_tiered` | `chrono_bt` | `true` | `4` | `true` | `true` |
| `C1` | `true` | `two_tiered` | `chrono_bt` | `true` | `0` | `true` | `true` |
| `C2` | `true` | `two_tiered` | `chrono_bt` | `true` | `4` | `true` | `true` |
| `D1` | `true` | `two_tiered` | `chrono_bt` | `true` | `4` | `false` | `false` |
| `D2` | `true` | `two_tiered` | `chrono_bt` | `true` | `4` | `true` | `true` |

## Telemetry and Cost Accounting

Every episode emits one JSONL record containing `env`, `task`, `config`, `epsilon`, `budget`, `seed`, `solved`, `steps`, `predictor_step_evals`, `verifier_calls`, `symbolic_cpu_ns`, `ood_events`, `cegar_splits`, `core_clauses`, and `cache_evictions`. Surrogate rollout work (`predictor_step_evals = samples * horizon * iterations`) is reported separately from `verifier_calls` and `symbolic_cpu_ns` so neural-like rollout savings are never conflated with SAT CPU overhead.

## Preregistered Hypotheses (`H0`–`H4`)

For every paired `(task, budget, seed)` instance at a fixed `epsilon`, `smcts report` computes `delta_i = metric(treatment) - metric(baseline)` oriented so `delta_i > 0` indicates improvement, and draws `N_boot = 2000` paired bootstrap resamples using seeded `ChaCha8Rng` to obtain `[ci_low, ci_high]` (95% CI):

- **`H0` (Perfect-Surrogate Sanity).** Evaluates `A3` at `epsilon = 0.0` on baseline Crafter and Zendo tasks. Marked `supported` iff solve rate equals `1.0` (`100%`); otherwise `falsified`.
- **`H1` (`R+` Clamping Over Flat MPC).** Compares `B1` vs. `B0` and `A3` vs. `B0` on long-horizon Crafter (`StonePickaxe`, `IronPickaxe`, `SurvivalHazard`) and multi-step Zendo tasks. Primary metric: `delta_solve = solve(treatment) - solve(B0)` (secondary: `evals(B0) - evals(treatment)`).
- **`H2` (Two-Tiered `R-` and `ChronoBT` + `PhaseSaving`).** Compares `A3` vs. `A1` (two-tiered vs. append-only `R-`) and `A3` vs. `A2` (`ChronoBT` vs. non-chronological backjumping). Metrics: `delta_solve = solve(A3) - solve(baseline)` and `delta_eval_saved = predictor_step_evals(baseline) - predictor_step_evals(A3)`, with `symbolic_cpu_ns` reported alongside.
- **`H3` (Hybrid CEGAR Refinement vs. Over-Pruning).** Compares `C2` (`D_max = 4`) vs. `C1` (`D_max = 0`). Primary metric: `delta_solve = solve(C2) - solve(C1)`.
- **`H4` (Grounded `I5` Energy + Conformal Margin vs. Unanchored Repulsion).** Compares `D2` (`energy_grounded = true`, `conformal_enabled = true`) vs. `D1` (`energy_grounded = false`, `conformal_enabled = false`). Metrics: `delta_ood_saved = ood_events(D1) - ood_events(D2)` and `delta_solve = solve(D2) - solve(D1)`.

## Classification Rule (`H1`–`H4`)

For each primary comparison at each `epsilon`:

- **`supported`:** `ci_low > 0.0`.
- **`falsified`:** `ci_high < 0.0`.
- **`inconclusive`:** `ci_low <= 0.0 <= ci_high`.

---

## Preregistered Phase 1 Neural Hypotheses (`M1` / Epic `E7`)

Registered prior to harvesting Phase 1 datasets or training any neural JEPA checkpoint. All evaluations use the trained Burn `0.22.1` SIGReg neural JEPA on `g15-01` CUDA `sm_86` (same `N_boot = 2000` paired bootstrap 95% CIs, compute-matched by `predictor_step_evals`):

- **`G12` (SIGReg Manifold Norm Audit).** On sealed `d_cal.jsonl`, measure empirical `||z||_2` distribution and 1D random-projection Epps-Pulley normality statistic. Verify whether `0.5 ||z||_2^2` acts as an integrable in-distribution prior without bimodal collapse.
- **`H1-neural` (`R+` Clamping Under Learned Dynamics).** Under real neural rollout drift (`H_safe = 5`), `A3` (`R+` clamping) achieves `ci_low(solve(A3) - solve(B0)) > 0.0` on multi-step Crafter (`StonePickaxe`, `IronPickaxe`, `SurvivalHazard`) and Zendo tasks at matched neural forward passes.
- **`H2-neural` (`ChronoBT` + `PhaseSaving` Avoidance of `A2` Inversion).** Under real neural prediction errors, `A3` achieves `ci_low(evals(A2) - evals(A3)) > 0.0` (avoiding the Phase 0 `A2` compute inversion) and `ci_low(evals(A1) - evals(A3)) > 0.0` without losing solve rate.
- **`H3-entangled` (Hysteresis-Gated CEGAR Under Entangled Neural Latents).** With `CegarPolicy` hysteresis (`min_pos >= 2`, `min_neg >= 2`, `min_separation_ratio >= 0.15`), compare `C2` (`D_max = 4`) vs. `C1` (`D_max = 0`) over learned neural `R^64 -> R^24` cells. Falsified if `C2` still fails to improve `delta_solve` or increases core-clause fragmentation even when learned cells exhibit mixed-witness entanglement.
- **`H4-pareto` (Budget-Annealed Grounded `I5` vs. Unanchored `D1` & Fixed `D2`).** Compare annealed grounded repulsion (`D2-annealed`) against unanchored `D1` and fixed-margin `D2`. Supported if `D2-annealed` retains `ci_low(ood(D1) - ood(D2-annealed)) > 0.0` while closing at least half of the Phase 0 `delta_solve` gap to `D1` on `IronPickaxe` and `StonePickaxe`.
