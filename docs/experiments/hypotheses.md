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

> **Alias note (`A3` / `C2` / `D2`):** In Phase 0 and Phase 1 `config.rs`, `A3`, `C2`, and `D2` execute identical `CoreConfig::a3()` and `EnergyConfig::grounded_default()` settings so each hypothesis family has an explicit paired label (`A3` vs `A1`/`A2`, `C2` vs `C1`, `D2` vs `D1`). They are **not** three independent experiments.
> **Correction note (`A1` / `C1`):** `A1` is `R+` + `AppendOnly` `R-` + `ChronoBT` + `PhaseSaving` (NOT blind pop `R-`). `C1` is `R+` + `TwoTiered` `R-` + `ChronoBT` + `PhaseSaving` + `cegar_d_max = 0` (NOT append-only without `R-`).

---

## Preregistered Phase 1-A Unconfounded Remediation Hypotheses (`N1`–`N6`)

Registered prior to any Phase 1-A rerun. All statistical tests cluster-bootstrap over independent **episode seeds** (`(env, task, seed)` — never treating budget rungs `[64, 128, 256]` of the same seed as IID samples) with Holm-Bonferroni family-wise correction (`p_holm`), include `D2_ANNEALED` directly in `generate_report`, and report explicit `H0` status. All neural modes disable solver oracle fallbacks (`guided_segment`, `pick_splitting_koan`, `consistent[0]`) and remove the `in_shell && !annealed` routing exemption; `ORACLE` is reported separately as an upper-bound control alongside `RANDOM`, `UNTRAINED`, and `NO_ENERGY`.

- **`N1` (Unconfounded Neural vs Controls).** With oracle fallbacks removed, unified OOD norm caps (`p99_norm`), matched CEM compute budgets (no `warm_start`/`stale_budget_clauses` sample multipliers), and non-double-padded `L_inf` conformal calibration, compare `A3` and `D2_ANNEALED` against `B0`, `RANDOM`, `UNTRAINED`, `NO_ENERGY`, and `ORACLE`. Supported iff `ci_low` beats `RANDOM` and `UNTRAINED` under seed-cluster bootstrap with `p_holm < 0.05`.
- **`N2` (Learned Leftover-Noise / Denoiser Energy Penalty).** Adding a noise-perturbed denoiser residual penalty (`--denoiser-weight > 0`) during CEM scoring reduces `ood_events` without sacrificing solve rate relative to `--denoiser-weight 0`.
- **`N3` (Seeded Multi-Step `H = 5/10` + Input-Noise Training).** Training with seeded initialization, full-split validation, data-fit PCA `R^64 -> R^24` projection, batch-size-scaled SIGReg (`T_n = B * EP`), radial chi-squared tail regularization (`EM-005`), input-noise augmentation, and `H = 5` or `10` multi-step rollout loss reduces multi-step rollout drift and `d_cal_linf_quantile` relative to 1-step training.
- **`N4` (Symbolic Subgoal Target Anchors).** Passing actual target subgoal anchors (`crafter_goal_anchor` / `zendo_goal_anchor`) into `neural_cem_plan` rather than the current state `&z_cell` improves solve rate or reduces predictor evaluations on long-horizon tasks.
- **`N5` (Multi-Model Ensemble Disagreement Stopping).** Stopping rollouts / escalating to the verifier when latent prediction disagreement variance across `>= 2` independently seeded checkpoints exceeds `--disagreement-threshold` lowers wasted neural evaluations and OOD events relative to single-model rollouts.
- **`N6` (Per-Domain Isolated vs Shared FiLM/SwiGLU Core).** Comparing `--core-mode isolated` (domain-specific encoder/predictor routing) against `--core-mode modulated` (shared FiLM/SwiGLU core conditioned on `domain_id`) on combined Crafter + full-66-rule Zendo trajectories, measuring validation MSE, `d_cal_linf_quantile`, and downstream solve rate.

---

## Locked Phase 1-A.2 Evaluation Protocol (`P1`–`P5`, Pre-Registered Before Reruns)

Adopted in `EXP-2026-12-23-011` after the peer review of `develop@ea39af8785f4`. Value-critic architecture work (Step 10) is held until `P1`–`P5` pass on fresh unseen maps.

- **`P1` (Identical Look-Ahead & Scoring Across Arms).** Every neural arm evaluates with fixed Crafter `cem_horizon = 5`, Zendo `cem_horizon = 1` over the unified `91`-move action catalog (`25` koan probes + `66` rule submissions), hidden counterexamples on wrong Zendo guesses, pure history features (no `consistent_rules()` leak), and default scoring (`potential_shaping = false`, `denoiser_weight = 0.0`).
- **`P2` (Strict Fresh-Seed Partitions, Zero Reuse).** Harvest uses `base_seed = 30000` (`train: 30000..30399`, `val: 30400..30447`, `d_cal: 30448..30543`) with zero episode cloning (`copied_transitions == 0`) and Crafter curriculum prefixes. Development selection uses fresh maps `400..447`. Sealed final confirmation runs once on untouched maps `500..547`.
- **`P3` (One Cluster Per Map Seed & Mandatory Controls).** Statistical tests filter to `b = 256`, cluster by `(env, seed)` (one value per map seed per domain), separate `crafter` and `zendo` verdicts alongside per-task tables and exact sign-test counts (`+wins/-losses`), exclude `n_clusters == 0` slots from Holm-Bonferroni, and downgrade every non-`H0` hypothesis when `p_holm >= 0.05`. Headline tables always include `B0`, `B0_UNTRAINED`, `RANDOM_STEP`, `A3` / `S*`, `UNTRAINED`, and Zendo `B0_MASKED`, `A3_MASKED`, `UNTRAINED_MASKED`, `RANDOM_MASKED`, and `CLUE_RANDOM`.
- **`P4` (Single-Factor 3-Seed Training Ladder).** Retrain `3` seeds (`2026..2028`) per rung on Colab `L4` with `>= 95%` random rollout-window coverage logged per run, fixed per-step conformal `alpha = 0.02` (`horizon_scale = 1`), `delta_progress` jump + rare-action weighting, and `50/50` domain-balanced minibatches: `R0` (1-step baseline) -> `R1` (`+ H=5` random rollout windows) -> `R2` (`+` input noise `0.03`) -> `R3` (`+` per-domain two-sided radial lock). Keep a factor only if fresh-map `B0` Crafter solves rise across the 3 seeds.
- **`P5` (Bottom-Up Symbolic Rebuild & Masked Zendo Gate).** Starting from `B0` on the winning Wave 2 checkpoint, test single components on dev maps `400..447` (`S1_ANCHOR`, `S2_EXCL`, `S3_HINTS`). Keep only components that beat `B0`, assemble `S_WIN`, and confirm once on sealed maps `500..547`. On Zendo, trained masked arms must beat both `UNTRAINED_MASKED` and `RANDOM_MASKED` on fresh maps.

---

## Preregistered Phase 1-B Follow-Up Protocol (`B1`–`B6`, Fresh Harvest `>= 40000`, Sealed `700..747`)

Registered prior to harvesting Phase 1-B datasets, training any Phase 1-B checkpoint, or touching sealed maps `700..747`. All development technique selection uses dev maps `400..447`; final confirmation runs once on brand-new untouched maps `700..747` (`48` seeds × `6` Crafter + `4` Zendo tasks, `b = 256`, seed-clustered bootstrap `N_boot = 2000`, active-only Holm-Bonferroni `p_holm < 0.05`).

- **`B1` (Rich Unaliased Observations + Contrastive Balanced Harvest + Action-Conditioned Feasibility).** Replacing scalar `tile / 13.0` with exact 14-class one-hot 3×3 neighborhood + unaliased Crafter stations/vitals/task + Zendo negative-koan & color-parity history (`200D`), paired with action-conditioned `head_rf(z_curr, a, z_next)`, weighted BCE feasibility, empirical per-domain `mu_prior`, unbiased BFS, contiguous Zendo episodes, and hard-negative contrastive probing reduces Crafter blocked-move false positives and improves Crafter `B0` and Zendo `B0_MASKED` over `r3_s2028`.
- **`B2` (Planner Horizon Execution & Exact Zendo Enumeration).** Separating planner mechanics from weights: executing verified prefixes (`prefix`) or receding-horizon MPC (`receding`) instead of all-or-nothing 5-step rejection raises Crafter solve rate on both `r3_s2028` and Phase 1-B checkpoints; exact 1-step enumeration (`<= 91` moves) beats stochastic `2×64` CEM on Zendo solve rate and steps at fewer predictor evaluations.
- **`B3` (Stabilized Multi-Step `H = 5` Rollout + Normalized Separated FiLM + EMA Target).** Separating normalized encoder/predictor FiLM adapters (`film_norm = true`) with per-domain mean-zero/var-one/radial lock across `z_0..z_H`, gradient clipping, cosine LR, and EMA target encoder cures `EM-010` norm explosion at `H = 5` and matches or beats `H = 1`.
- **`B4` (Value Critic `V(z)` & Policy Prior `pi(a|z)` Breaking the Late-Tech `0/48` Wall).** Adding a Monte-Carlo-trained Value Critic `V(z)` (`T3`) and Policy Prior `pi(a|z)` (`T4`) to prior-guided value-JEPA planning lifts `StonePickaxe`, `IronPickaxe`, and `SurvivalHazard` strictly above `0/48` on unseen dev (`400..447`) and sealed (`700..747`) maps while beating `RANDOM_STEP`, `UNTRAINED`, and pure `H = 1` JEPA (`T1`).
- **`B5` (Active `R-` Action Masking & Reachable Hysteresis CEGAR).** Wiring `R-_core` refuted actions into Crafter `allowed_actions` and deferring cell bans during hysteresis witness accumulation makes `cegar_splits > 0` reachable in live neural rollouts (`C2` vs `C1` genuinely distinguishable), enabling an unconfounded empirical verdict on `H3-entangled` and `A3` vs `B0`.
- **`B6` (Data Scale & Capacity Ablation).** Comparing `~300k` vs `>= 1.5M` balanced transitions (`base_seed = 40000`) and model width (`hidden = 512` vs `hidden = 768`) isolates whether remaining gaps on `IronPickaxe` / `ParityAndColor` are data-limited, capacity-limited, or search-limited.

---

## Preregistered Phase 1-C Remediation Protocol (`C1`–`C4`, Fresh Harvest `>= 50000`, Sealed `800..847`)

Registered prior to harvesting Phase 1-C datasets, training any Phase 1-C checkpoint, or touching brand-new sealed maps `800..847` (`700..747` was spent in `EXP-2026-12-23-018` and is never reused as an untouched sealed holdout). All development ablations run on dev maps `400..447`; final confirmation runs once on untouched maps `800..847` (`48` seeds × `6` Crafter + `4` Zendo tasks, `b = 256`, seed-clustered bootstrap `N_boot = 2000`, active-only Holm-Bonferroni `p_holm < 0.05`).

- **`C1` (Sound Action-Level `R-` + Decoupled Subgoal Anchor Fixes `EM-012` & `EM-013`).** Adding missing state-legality fields (`front_tile`, `adj_table`, `adj_furnace`, `coal`, `iron`, `wood_sword`, `iron_pickaxe`) to `CrafterStateKey`, adding `--target-anchor none` to remove `126`-dim current-patch anchoring when Value Critic `V(z)` is active, softening `verified_hints` when Policy Prior is active, and removing state-cell self-blocking of verified-legal actions reverses the `-32` task `EM-013` gap on `T9` (`A3 >= B0`) and cures the `H = 1` receding freeze (`EM-012`).
- **`C2` (Outcome-Indexed Coarse-Root CEGAR Unlocks Live `H3-entangled` Splits).** Indexing CEGAR cells on predicted transition outcomes (`best_cell` = projected `z_next`) from a coarse root cell (`allow_unit_root = true` when `cegar_d_max > 0`) with witness partitioning across child splits and pre-witness ban deferral yields `cegar_splits > 0` in live neural Crafter rollouts, enabling an unconfounded `C2` (`d_max = 4`) vs `C1` (`d_max = 0`) empirical test.
- **`C3` (Rare-Action Class-Balanced Policy/Value Loss + Late-Tech Curriculum + On-Policy DAgger).** Expanding Crafter curriculum prefixes to cover `PlaceFurnace`, `MakeIronPickaxe`, and `SurvivalHazard`, collecting on-policy `T9` DAgger failure-recovery trajectories on disjoint training seeds `>= 50000`, and applying inverse-frequency rare-action policy & late-milestone value weighting (`--policy-rare-boost`) lifts `IronPickaxe` strictly above `T9`'s `4/48 (8.3%)` and lifts 3-seed Crafter solve rate on dev `400..447` and untouched sealed `800..847` while maintaining `192/192` masked Zendo.
- **`C4` (Burn Fusion & `SpindleSink` WAL-Full Circuit Breaker).** Empirically test Burn `fusion` backend compatibility/speed and prevent WAL-full retry storms via a consecutive-transient circuit breaker in `SpindleSink`.
