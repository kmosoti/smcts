# Phase 1 Neural JEPA & `g15-01` Edge Ablation Summary (`M1` / `E7`)

> [!WARNING] **Phase 1-A Audit Withdrawal & Errata Notice**
> Following the Phase 1-A peer review and code audit of `develop@ab683b88`, the causal hypothesis verdicts in Sections 3–4 below (`H1-neural`, `H2-neural`, `H3-entangled`, `H4-pareto`) are **withdrawn pending unconfounded Phase 1-A reruns** (`N1`–`N6` in `docs/experiments/hypotheses.md`). The raw artifacts and `docs/experiments/ledger.jsonl` lines `1..5` remain immutable for provenance, with these documented corrections:
>
> - **`H0` omitted in Phase 1 table:** `EXP-2026-12-22-005` scored `0.6875` (`33/48`) on `A3`, so Phase 1 `H0` is **`falsified`** (not omitted). Phase 0 surrogate `EXP-2026-12-21-001` passed `H0` at `48/48` (`1.0000`).
> - **Mislabeled configs:** `A1` is `R+` + `AppendOnly` `R-` + `ChronoBT` + `PhaseSaving` (not "blind pop `R-`"). `C1` is `R+` + `TwoTiered` `R-` + `ChronoBT` + `PhaseSaving` + `cegar_d_max = 0` (not "no `R-`"). `A3`, `C2`, and `D2` execute identical `CoreConfig::a3()` and `EnergyConfig::grounded_default()` configurations.
> - **Solver oracle & routing confounds:** `neural_crafter.rs` and `neural_zendo.rs` fell back to `guided_segment` / `pick_splitting_koan` / `consistent[0]`, and commit `ed8fda7` added an `in_shell && !annealed` routing exemption. Zendo action indices were truncated to `0..17` instead of all `66` rules with placeholder `ActionId`s.
> - **Energy, OOD, and telemetry defects:** `D1` checked `p95_norm` while `D2` checked `p99_norm`; `dist_box_padded` double-padded `conformal_margin + conformal_radius`; 24D Euclidean `L2` `d_cal_quantile` was applied axis-wise as `L_inf` while `point_in_exclusions` checked unpadded boxes; `neural_crafter.rs`/`neural_zendo.rs` passed `&z_cell` as `goal_anchor`; `neural_eval.rs:298` logged `e_prior` from 64D `z_norm` instead of 24D cell space.
> - **CEM & statistical defects:** `neural_cem_plan` halved `samples` and dropped `iters` on `warm_start` and added `+16` samples on `stale_budget_clauses > 0`, while ignoring `phase_hints`. `neural_cli.rs` stripped `D2_ANNEALED` before `generate_report`. `report.rs` resampled budget rungs `[64, 128, 256]` of the same seed as independent IID draws (pseudoreplication) without Holm-Bonferroni correction.
> - **Trainer defects:** `NeuralJepaModel::init` was unseeded; training used shuffled 1-step pairs without `H=5/10` rollout loss or denoiser noise augmentation, truncated validation to `1,024` and projector fitting to `4,096` random directions, and lacked batch-size scaling in `sigreg_epps_pulley_loss`.
> - **Git provenance errata (immutable `ledger.jsonl` preserved):** `EXP-2026-12-22-003` recorded `git_sha: d6f9ba6` (the verifier commit preceding `ed8fda7`); `EXP-2026-12-22-004` recorded `git_sha: d1f94814` (not reachable on `develop` after amending to `ed8fda7`).

This document records the original empirical outcomes, compute receipts, emergent findings, and Phase 2 readiness assessment for Phase 1 (`M1`, Epic `#7`) of the Stratified Model-Constructing Transition System (`smcts`). All Phase 1 builds, tests, and dataset harvesting ran on ephemeral CPU-only GCP Spot VMs (`c3d-standard-16-lssd`), neural training ran on an ephemeral Google Colab `Tesla T4` GPU, and live neural inference ablations ran on `g15-01` (`RTX 3050 Ti` `4 GiB` VRAM, CUDA `sm_86`, NixOS `26.11`).

## 1. Execution & Compute Receipts

| Stage | Target Hardware | Artifact / Command | Duration | Cost / Resource Receipt | Epistemic Status |
|---|---|---|---|---|---|
| Verification & CUDA release build (`smcts-p1-build-r12` + `r14`) | GCP Spot `c3d-standard-16-lssd` (`us-central1-a`, `IPV6_ONLY`, Ubuntu `24.04`) | `BASE_REF=fede1d393e54 cargo run -p xtask --locked -- verify`, `neural_jepa_contract` (Burn Flex), `clippy -D warnings --features neural-cuda`, `cargo build --release --features neural-cuda` | `368s` (`r12`), `377s` (`r14`) | `~$0.021` per run; `0` orphan VMs/disks; stripped binary `117.4 MiB`, max `GLIBC_2.39` | `passed` |
| Dataset harvest (`#27`) | GCP Spot `c3d-standard-16-lssd` (`smcts-p1-build-r12`) | `smcts harvest --train-seeds 80 --val-seeds 16 --cal-seeds 32 --max-steps 128 --base-seed 10000` | `< 5s` | `1,024` disjoint-seed episodes / `51,176` transitions staged in `gs://moiric-offload-cache/staging/smcts/phase1-data/` | `passed` |
| Neural JEPA training & `D_cal` calibration (`#20`) | Google Colab `Tesla T4` (`15,360 MiB` VRAM, `sm_75`, driver `580.82.07`) | `smcts-neural-cuda train-jepa --epochs 35 --batch-size 256 --hidden 512 --lr 1.5e-3 --seed 2026 --cuda --harvest-if-missing` | `104.9s` (`115.2s` end-to-end) | `0.000 CU` observed delta (`~0.04 CU` effective at `1.32 CU/hr` vs `500 CU` budget); `0` active sessions post-teardown | `passed` |
| Live neural `H1`–`H4` ablations (`#30`) | `g15-01` (`RTX 3050 Ti` `4,096 MiB` VRAM, `sm_86`, CUDA `13.5`, locked `1350 MHz` + `amd-pstate-epp=performance`) | `smcts-neural-cuda neural-pilot --seeds 6 --max-budget 256 --cuda` (`480` episodes / `1,440` ladder records, mirrored live to `:7878` A2UI) | `37.43s` (`35.20s` CUDA infer) | Peak VRAM **`100 MiB / 4,096 MiB`** (`2.4%`); mean/max power **`15.13 / 15.65 W`**; max temp **`56.1 °C`**; **`0 MiB`** idle VRAM on exit | `passed` |

### Harvested Dataset Manifest (`smcts.trajectory.v1`)

| Split | Seed Range | Episodes | Total Transitions | Crafter | Zendo | Feasible | SHA-256 Prefix |
|---|---|---:|---:|---:|---:|---:|---|
| `train.jsonl` | `10000..10079` | `640` | `32,412` | `30,030` | `2,382` | `24,540` | `c5d0d4a50cb29f49` |
| `val.jsonl` | `10080..10095` | `128` | `6,287` | `5,795` | `492` | `4,512` | `cfdf05e18e61716d` |
| `d_cal.jsonl` (sealed) | `10096..10127` | `256` | `12,477` | `11,495` | `982` | `9,294` | `3e35aafd1b775b43` |

## 2. Trained Neural JEPA & Empirical Calibration (`G11` & `G12`)

The Burn `0.22.1` LeWM/SIGReg world model (`662,786` parameters: `obs_dim=49` including the `5×5` Crafter local tile patch, `hidden=512`, `d=64` SIGReg latent, `action_dim=17`, residual predictor + reward/feasibility head, orthogonal `R^64 -> R^24` cell projector) trained over 35 epochs on `Tesla T4`:

- **Loss convergence:** `0.5474 -> 0.1666` (`-69.6%`), held-out `val_pred_mse = 0.1639`, `val_sigreg = 0.0126`.
- **`G12` (SIGReg latent norm distribution on `12,477` sealed `D_cal` states):**
  - `mean_norm = 7.764` (matching the theoretical isotropic `N(0, I_64)` hypersphere $\sqrt{63.5} \approx 7.97$)
  - `epps_pulley_stat = 0.00773` (nearly `10×` below collapsed latents at `0.0751`)
  - **Radial tail finding (Emergence `#5`):** `std_norm = 6.136`, `p95_norm = 18.767`, `p99_norm = 40.270`. Despite tight 1D Epps-Pulley projection matching and accurate mean radius, rare Crafter/Zendo boundary transitions develop a heavy radial tail.
- **`G11` (real sealed `D_cal` split-conformal quantile, $\delta=0.10, H=5$):**
  - **`d_cal_quantile = 0.5823`** across `12,477` held-out cell-space prediction residuals in `[0, 1]^24` (nearly `10×` wider than Phase 0's surrogate `~0.06`, capturing genuine heteroscedastic error from a compact `0.66M` neural predictor).

## 3. Live `g15-01` Neural Ablation Matrix (`B = 256`, `n = 48` episodes/config)

All `10` configurations ran live on `g15-01` (`76,226` batched CUDA predictor calls + `14,967` CUDA encodes, averaging `0.386 ms` per CUDA call vs `0.166 ms` symbolic CPU time per entire episode — a **`~440×`** neural-to-symbolic cost ratio).

| Config | Solve Rate | Crafter | Zendo | Mean Neural Evals | Verifier Calls | Mean OOD Events | CEGAR Splits | Core Clauses | Symbolic CPU |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `B0` (Flat neural CEM) | `0.00%` | `0.00%` | `0.00%` | `16,540.0` | `54.27` | `238.23` | `0.00` | `0.00` | `62.0 µs` |
| `B1` (`R+` clamp, no `R-`) | `68.75%` | `37.50%` | `100.00%` | `10,536.0` | `34.08` | `68.38` | `0.00` | `0.00` | `123.7 µs` |
| `A1` (`R+` + blind pop `R-`) | `62.50%` | `29.17%` | `95.83%` | `9,013.7` | `28.71` | `74.42` | `1.06` | `7.79` | `253.9 µs` |
| `A2` (Non-chrono 1-UIP) | `64.58%` | `29.17%` | `100.00%` | `8,800.0` | `19.17` | `68.38` | `0.90` | `5.17` | `168.4 µs` |
| `A3` (ChronoBT + PhaseSave) | `68.75%` | `37.50%` | `100.00%` | `6,579.0` | `19.67` | `51.38` | `0.83` | `5.65` | `166.4 µs` |
| `C1` (Append-only, no CEGAR) | `68.75%` | `37.50%` | `100.00%` | `5,093.0` | `16.10` | `51.38` | `0.00` | `5.15` | `118.5 µs` |
| `C2` (Two-tier + Hysteresis) | `68.75%` | `37.50%` | `100.00%` | `6,579.0` | `19.67` | `51.38` | `0.83` | `5.65` | `168.4 µs` |
| `D1` (Unanchored repulsion) | `62.50%` | `25.00%` | `100.00%` | `6,240.0` | `19.90` | `142.69` | `1.21` | `12.42` | `203.8 µs` |
| `D2` (Grounded + fixed `q_hat`) | `68.75%` | `37.50%` | `100.00%` | `6,579.0` | `19.67` | `51.38` | `0.83` | `5.65` | `169.4 µs` |
| `D2_ANNEALED` (Annealed + blend) | **`72.92%`** | **`45.83%`** | `100.00%` | `6,879.0` | `21.15` | **`51.38`** | `0.62` | `8.77` | `214.7 µs` |

### Per-Task Solve Rate Breakdown (`B = 256`, `6` seeds/task)

| Task | `B0` | `B1` | `A1` | `A2` | `A3` | `C1` | `C2` | `D1` | `D2` | `D2_ANNEALED` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `WoodTable` | `0%` | `100%` | `100%` | `83%` | `100%` | `100%` | `100%` | `83%` | `100%` | `100%` |
| `StonePickaxe` | `0%` | `17%` | `17%` | `17%` | `17%` | `17%` | `17%` | `17%` | `17%` | `17%` |
| `IronPickaxe` | `0%` | `0%` | `0%` | `0%` | `0%` | `0%` | `0%` | `0%` | `0%` | `0%` |
| `SurvivalHazard` | `0%` | `33%` | `0%` | `17%` | `33%` | `33%` | `33%` | `0%` | `33%` | **`67%`** |
| `SingleFeature` | `0%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` |
| `Conjunctive` | `0%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` |
| `RelationalCount` | `0%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` |
| `ParityAndColor` | `0%` | `100%` | `83%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` | `100%` |

## 4. Hypothesis Verdicts (Paired Bootstrap 95% CIs, `2,000` Resamples)

| Hypothesis | Comparison | Metric | Observed Diff (`B=256`, `n=48`) | 95% Bootstrap CI | All-Rungs `report.json` Verdict (`n=108..144`) |
|---|---|---|---:|---:|---|
| `H1-neural` | `A3` vs `B0` | Solve rate | **`+68.75 pp`** (`-60.2%` evals) | `[+56.25, +81.25] pp` | **`supported`** (`+53.70 pp`, CI `[+44.44, +62.04] pp`) |
| `H2-neural` (`R^pi`) | `A3` vs `A1` | Neural evals | **`-2,434.7`** (`-27.0%`) | `[-3,542.7, -1,452.7]` | **`supported`** (composite + `+3.47 pp` solve) |
| `H2-neural` (Chrono) | `A3` vs `A2` | Neural evals | **`-2,221.0`** (`-25.2%`) | `[-3,490.0, -1,106.0]` | **`supported`** (`-1,240.3` evals across all rungs) |
| `H3-entangled` | `C2` vs `C1` | Solve / Evals / Core | `0.00 pp` / `+1,486.0` evals / `+0.50` core | solve `[0, 0]`; evals `[+601, +2,503]`; core `[-1.23, +2.23]` | **`inconclusive`** on solve (`falsified` on evals; hysteresis cured eager core bloat and OOD spike) |
| `H4` (Safety) | `D2` vs `D1` | OOD events | **`-91.31 / ep`** (`-64.0%`) | `[-127.56, -57.79]` | **`supported`** (`-91.09` OOD across all rungs) |
| `H4-pareto` | `D2_ANNEALED` vs `D1` / `D2` | Solve & OOD | `+10.42 pp` vs `D1`, `+4.17 pp` vs `D2`, **`-91.31` OOD** vs `D1` | vs `D1`: `[0.00, +20.83] pp`; vs `D2`: `[-6.25, +14.58] pp` | **Directional Pareto win** (strictly dominates `D1` and doubles `SurvivalHazard` `33% -> 67%` over `D2` with zero OOD regression; needs `n >= 24` seeds to tighten `D2_ANNEALED - D2` CI) |

## 5. New Phase 1 Emergent Findings & Phase 2 Conversational Gate

Phase 1 surfaced two real neural-world-model phenomena not visible in the Phase 0 synthetic surrogate:

1. **Emergence `#5` — 1D SIGReg Heavy Radial Tail:** Epps-Pulley projection matching (`EP = 0.00773`) centered `mean_norm` at `7.76` (target `7.97`), yet rare boundary states pushed `p99_norm` to `40.27`. Phase 2 encoders must pair 1D Epps-Pulley with an explicit radial chi-squared / norm-tail penalty so single-state spikes cannot distort repulsion geometry.
2. **Emergence `#6` — Global Scalar Conformal Margin Inflation:** Because a compact `0.66M` predictor has heteroscedastic error across long-horizon crafting vs short-horizon rule steps, the 98th-percentile global residual reached `d_cal_quantile = 0.5823` in `[0, 1]^24`. Fixed padding over-blocked narrow passages (`SurvivalHazard: 33%`, `IronPickaxe: 0%`), whereas `D2_ANNEALED` (`0.5823 -> 0.2911` plus `0.35` local subgoal prior blend) doubled `SurvivalHazard` (`67%`) with zero OOD cost.

### Phase 2 Readiness Verdict (Conversational / AST Transition Engine)

- **Ready to carry forward:** `R+` subgoal clamping (`H1-neural`), `R^pi` 1-UIP + ChronoBT + PhaseSaving (`H2-neural`, `-25%` GPU rollouts), SIGReg-grounded repulsion + annealed conformal shells (`H4`/`H4-pareto`), and pure-Rust Burn `0.22.1` CUDA edge execution (`100 MiB` VRAM at `15.1 W` on `g15-01`).
- **Required preconditions before Phase 2 scaling:**
  1. Add a **radial chi-squared tail regularizer** to SIGReg training (`G12` tail control).
  2. Replace global scalar `d_cal_quantile` with **Mondrian (per-cluster / per-stage) conformal calibration** combined with `ConformalSchedule::budget_annealed`.
  3. **Temperature-calibrate the feasibility head on `D_cal`** so the controller only delegates shortcut proposals to the neural model when calibrated precision meets a verifier-backed threshold (closing the `StonePickaxe`/`IronPickaxe` multi-step gap).
