# Phase 1-A Multidimensional Synthesis and Phase 1-B Blueprint

> [!WARNING] **Peer-Review Errata & Corrected Verdicts (`EXP-2026-12-23-011`)**
> Independent review of `develop@ea39af8785f4` confirmed every published solve count and `EM-007` (`M6` Zendo shrinkage), while uncovering defects that void Zendo conclusions and weaken several Crafter claims:
> - **Zendo action-codec mismatch (`3.1`, `3.2`):** `harvest_env.rs:112-142` trained single-step IDs while `zendo_policy.rs:52-55` decoded 2-step `a0 * 17 + a1`, mapping learned `{0, 1}` pairs onto Rule `0` or Rule `4` (`0/1044` experiments in `M1`). `consistent_rules()` also fed neural inputs (`neural_zendo.rs:89`). Adding a naive never-repeat mask lifts `UNTRAINED` (`89/192`) above `M1` (`82/192`) and `RANDOM` (`85/192`).
> - **Rollout-window starvation (`3.3`):** `neural_train.rs:160` indexed `epoch * 7 + steps` into `train_rollout.rs:169`, covering only `1,231 / 237,115` (`0.52%`) windows for `M2`/`M6` (`~778×` repeat).
> - **Symbolic regression & omitted `UNTRAINED` control (`3.4`, `3.5`, `3.10`):** `B0` beat `A3` on `WoodTable` pooled `49` vs `28/144` (`p = 0.009`). On `WoodTable`, `UNTRAINED` scored `0/48` vs `M1 B0 = 25/48` and `M1 A3 = 13/48` (`p = 0.0002`, fair 1-step random `1/48`). On Zendo, `A3` (`14–18/192`) trailed `UNTRAINED` (`21–22/192`). `H2`'s `2–4%` eval savings occurred mainly in unsolved games (veto truncation `96` vs `117` steps); `A1 == A3`.
> - **Harvest cloning, mixed settings & stats (`3.6`–`3.9`, `3.11`):** `07a` (`H=3`, default) vs `07b/c` (`H=5`, potential+denoiser) mixed settings with models; `seeds 300..323` were replayed inside `300..347`; `train.jsonl` held `113,797` distinct rows in `255,096` and weighted progress *level* rather than *jump*; `N3` is not shown (`4,847×` OOD drop came from two Zendo families in `M1`); `N5` is untested (`max`-over-64 gate fired `100%` even aligned); full-`d_cal` `wAU` is `M1 = 0.972` vs `M2 = 0.951` (not `0.857` vs `1.000`). All Phase 1-A.2 reruns follow the locked protocol `P1`–`P5` in `docs/experiments/hypotheses.md`.

This document synthesizes the completed Phase 1-A unconfounded verification, training, weight-autopsy, and `g15-01` edge evaluation campaign (`EXP-2026-12-22-006` through `EXP-2026-12-22-010`, code at `7377c439134e` (rebased onto `develop` as `76a716b51156` in PR #38), base `ab683b88`). All measurements below come directly from the immutable artifacts published on Hugging Face Hub (`phase1a-trajectories` at `124a89ff`, `phase1a` checkpoints at `3d781aef`, and `phase1a-evals` at `91a0fd05`; `32/32` ledger outputs verified remotely with `0` mismatches and `68` recursive files in `phase1a-evals`).

## Key Findings

When you strip out solver oracle fallbacks, asymmetric norm caps, double conformal padding, and synthetic Cross-Entropy Method (CEM) sample multipliers, the bottleneck in `smcts` stops looking like a raw prediction-error problem and turns into three concrete structural failures:

1. **Metric collapse in shared FiLM modulation (`EM-007`).** The FiLM + SwiGLU shared model (`M6`) looked twice as accurate on raw validation mean squared error (`val_pred_mse = 0.0657–0.0921` versus `0.1317–0.1398` for isolated `M2`). A scale-invariant autopsy on held-out calibration rows revealed why: `M6` shrank its Zendo latent coordinates until the identity baseline error fell `10.2×` (`id_mse: 0.3313 -> 0.0326`, mean vector norm `7.25 -> 4.40`). Its normalized MSE (`pred_mse / id_mse`) actually degraded to `0.886–0.977` (barely below predicting zero state change).
2. **Latent-basis mismatch in independent ensembles (`EM-008`).** Stopping rollouts when two independently seeded SIGReg encoders disagree failed across both `M2` (`206,880` stops) and `M6` (`206,899` stops), driving `WoodTable` solve rates to `0/24`. Each encoder satisfies isotropic Gaussianity up to an arbitrary orthogonal rotation in `R^64`; passing model A's latent vector straight into model B's predictor and comparing raw outputs measures coordinate-frame misalignment, not dynamics uncertainty.
3. **Horizon, value, CEGAR, reporting, and discrete conflict-masking bottlenecks (`EM-009`).** Even with oracle-free routing and a `4,847×` out-of-distribution (OOD) drop from the radial chi-squared regularizer (`M1` `A3` `75.73` OOD/ep down to `M2` `A3` `0.016` OOD/ep under a tighter `norm_cap` of `12.0` vs `20.98`), no neural arm solved `StonePickaxe`, `IronPickaxe`, or `SurvivalHazard` (`0/48`), `A3` triggered `0.0` Counterexample-Guided Abstraction Refinement (CEGAR) splits, and `RANDOM` beat `A3` on Zendo (`73/192` versus `14–18/192`). On Zendo, continuous latent-space exclusions do not mask out already-refuted discrete rule indices inside CEM sampling, so deterministic neural attractors re-propose dead rules while uniform random sampling moves on.

Epistemic status summary across the campaign:

- **Execution gates (`EXP-2026-12-22-007` through `010`):** `passed` (`6/6` Spot gates, `10` trained checkpoints, `11 × 24`-seed and `3 × 48`-seed sweeps, `51,456` total completed episodes, `14,588,151` batched CUDA predictor calls, `0` orphan VMs, `0 MiB` idle VRAM post-exit).
- **Audit erratum (`EXP-2026-12-22-006`):** `inconclusive` (withdrew `EXP-2026-12-22-005` causal claims; preserved lines `1..5` of `ledger.jsonl`).
- **`H0` (perfect-surrogate / neural sanity at `b = 256`):** `falsified` across every Phase 1-A sweep (`0.026–0.073` overall solve rate).
- **`N1` (`A3` vs `RANDOM` overall):** `falsified` on `07a`, `07b`, and `07c` (`p_holm = 0.0165–0.0170`), driven by Zendo (`RANDOM = 73/192` vs `A3 = 14–18/192`); Crafter `WoodTable` ran the opposite direction (`RANDOM = 0/48` vs `M1 B0 = 25/48`, `M1 A3 = 13/48`).
- **`N2` (denoiser residual penalty without energy vs `NO_ENERGY`):** `inconclusive` across `03c`, `07b`, and `07c`.
- **`H2` (`A3` vs `A2` composite solve + evals saved):** `supported` family-wise on `M3` (`24`-seed, `p_holm = 0.0450`); directionally positive on all three `48`-seed confirmations (`+2.44%` to `+3.54%`, `p_raw = 0.0045–0.0145`) but `inconclusive` under `report.rs`'s Holm-Bonferroni correction (`p_holm = 0.1304–0.4203`, inflated by `18` empty `n_clusters = 0` epsilon placeholders in the `33–34` comparison family).
- **`H1` (`A3` vs `B0`), `H3` (`C2` vs `C1`), `H4` (`D2` vs `D1`):** `inconclusive` under Holm-corrected seed-cluster bootstrap; `D2` beat `D1` on `WoodTable` solve count across all three `48`-seed sweeps (`13 vs 2`, `7 vs 0`, `8 vs 0`).

## 1. Dataset Harvest and Rare-Action Rebalancing (`EXP-2026-12-22-007`)

The Wave 2 Spot run (`smcts-p1a-build-r3`, `c3d-standard-16-lssd`, `478s`, `~$0.027`) passed all six CI gates (`arch`, `ledger-check`, `check-trust-boundary`, `smcts-jepa --features neural-burn` tests, `clippy --features neural-cuda -D warnings`, and `PROPTEST_CASES=10000 cargo xtask soak`), produced a stripped `117.6 MiB` `GLIBC_2.39` binary, and harvested `298,595` transitions across disjoint seeds (`base_seed = 20000`, `max_steps = 160`, `--rebalance-milestones`, full `66`-rule Zendo action space).

| Split | Seed Range | Episodes | Total | Crafter | Zendo | Feasible | Bytes | SHA-256 Prefix |
|---|---|---:|---:|---:|---:|---:|---:|---|
| `train.jsonl` | `20000..20239` | `1,920` | `255,096` | `240,978` | `14,118` | `183,517` | `175,733,792` | `8473d95bffa8297d` |
| `val.jsonl` | `20240..20271` | `256` | `14,730` | `13,778` | `952` | `10,785` | `10,159,593` | `e8915795998130a1` |
| `d_cal.jsonl` | `20272..20335` | `512` | `28,769` | `26,806` | `1,963` | `21,724` | `19,733,095` | `6da380562795cb86` |

### Rare Feasible Crafter Action Coverage (`train.jsonl`)

Scaling from `80` to `240` seeds (`3×` seed count) with Crafter milestone rebalancing lifted every rare crafting action by `6.9×` to `50.0×`, and moved `MakeIronSword` off zero:

| Action ID | Action | Phase 1 (`32,412` rows) | Phase 1-A (`255,096` rows) | Gain |
|---:|---|---:|---:|---:|
| `7` | `PlaceStone` | `33` | `283` | `8.6×` |
| `8` | `PlaceTable` | `264` | `1,931` | `7.3×` |
| `9` | `PlaceFurnace` | `25` | `309` | `12.4×` |
| `11` | `MakeWoodPickaxe` | `126` | `998` | `7.9×` |
| `12` | `MakeStonePickaxe` | `65` | `627` | `9.6×` |
| `13` | `MakeIronPickaxe` | `7` | `48` | `6.9×` |
| `14` | `MakeWoodSword` | `54` | `593` | `11.0×` |
| `15` | `MakeStoneSword` | `1` | `50` | `50.0×` |
| `16` | `MakeIronSword` | `0` | `3` | `∞` (was `0`) |

## 2. Colab `L4` Ten-Checkpoint Training Matrix (`EXP-2026-12-22-008`)

All ten Burn CUDA checkpoints trained on an ephemeral NVIDIA `L4` (`4,785s` total wall time, `3.44 CU` spent, `3,863.34 CU` remaining, `0` active assignments after teardown). Every checkpoint uses seeded initialization, full-split validation, data-fit PCA `R^64 -> R^24` projection, batch-size-scaled SIGReg, and separate `L2` / `L_inf` sealed `D_cal` quantiles.

| Checkpoint | Params | Core / Horizon / Filter | `val_mse` | `L_inf q` | `mean_norm` | `std_norm` | `p99_norm` | `EP` | `wall_s` |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| `M1_1step_iso_s2026` | `662,786` | isolated / `H=1` / all | `0.13497` | `0.3678` | `7.44` | `2.375` | `20.98` | `0.0033` | `195` |
| `M2_h5_den_iso_s2026` | `662,851` | isolated / `H=5` + den / all | `0.13171` | `0.3667` | `7.23` | `0.635` | `9.21` | `0.0046` | `449` |
| `M2_h5_den_iso_s2027` | `662,851` | isolated / `H=5` + den / all | `0.13975` | `0.3638` | `7.34` | `0.633` | `9.08` | `0.0051` | `447` |
| `M2_h5_den_iso_s2028` | `662,851` | isolated / `H=5` + den / all | `0.13364` | `0.3609` | `7.26` | `0.606` | `9.16` | `0.0082` | `447` |
| `M3_h10_den_iso_s2026` | `662,851` | isolated / `H=10` + den / all | `0.15514` | `0.3895` | `7.77` | `0.669` | `9.86` | `0.0041` | `654` |
| `M4_crafter_only_s2026` | `662,851` | isolated / `H=5` + den / crafter | `0.14273` | `0.3552` | `7.25` | `0.561` | `8.64` | `0.0051` | `418` |
| `M5_zendo_only_s2026` | `662,851` | isolated / `H=5` + den / zendo | `0.20354` | `0.5862` | `7.21` | `1.614` | `11.08` | `0.0086` | `138` |
| `M6_h5_den_film_s2026` | `671,427` | FiLM/SwiGLU / `H=5` + den / all | `0.06572` | `0.3169` | `6.28` | `0.920` | `8.26` | `0.0062` | `615` |
| `M6_h5_den_film_s2027` | `671,427` | FiLM/SwiGLU / `H=5` + den / all | `0.09210` | `0.4125` | `6.34` | `1.091` | `8.69` | `0.0091` | `614` |
| `M6_h5_den_film_s2028` | `671,427` | FiLM/SwiGLU / `H=5` + den / all | `0.07555` | `0.3421` | `6.61` | `1.011` | `9.02` | `0.0069` | `609` |

The radial chi-squared regularizer closed the `EM-005` heavy-tail defect directly: `p99_norm` dropped from `40.27` (`M0`, Phase 1) and `20.98` (`M1`, 1-step) down to `9.08–9.21` across all three `M2` seeds, while keeping the Epps-Pulley normality statistic tightly bounded (`0.0046–0.0082`).

## 3. Scale-Invariant Weight Autopsy (`EXP-2026-12-22-009`)

Raw latent MSE rewards an encoder for shrinking its coordinate scale whenever no variance floor anchors each domain separately. The autopsy evaluated `250` strided Crafter and `250` strided Zendo rows from sealed `d_cal.jsonl` and normalized prediction error against the identity baseline (`norm_mse = pred_mse / id_mse`):

| Model | C `pred` | C `id` | C `norm` | C `||z||` | C `wAU` | Z `pred` | Z `id` | Z `norm` | Z `||z||` | Z `wAU` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `M0_published` | `0.0745` | `0.1661` | `0.4489` | `6.27` | `0.9669` | `1.1892` | `1.1903` | `0.9991` | `25.48` | `0.2500` |
| `M1_1step_iso_s2026` | `0.1195` | `0.5683` | `0.2104` | `6.83` | `0.8571` | `0.3582` | `0.9732` | `0.3681` | `12.65` | `0.5000` |
| `M2_h5_den_iso_s2026` | `0.1492` | `0.6202` | `0.2405` | `7.21` | **`1.0000`** | `0.1301` | `0.3313` | `0.3926` | `7.25` | `0.0000` |
| `M2_h5_den_iso_s2027` | `0.1572` | `0.6492` | `0.2421` | `7.31` | **`1.0000`** | `0.1145` | `0.1624` | `0.7048` | `7.40` | `0.5000` |
| `M2_h5_den_iso_s2028` | `0.1359` | `0.6795` | `0.1999` | `7.25` | **`1.0000`** | `0.1262` | `0.3454` | `0.3654` | `7.38` | `0.5000` |
| `M3_h10_den_iso_s2026` | `0.1760` | `0.7250` | `0.2428` | `7.70` | `0.9568` | `0.1095` | `0.1449` | `0.7552` | `8.48` | `0.0000` |
| `M4_crafter_only_s2026` | `0.1543` | `0.6684` | `0.2308` | `7.17` | **`1.0000`** | `0.2597` | `0.2178` | `1.1924` | `6.58` | `0.0000` |
| `M5_zendo_only_s2026` | `0.2206` | `0.1773` | `1.2442` | `6.02` | `0.5062` | `0.1587` | `0.6765` | `0.2346` | `7.10` | `0.5000` |
| `M6_h5_den_film_s2026` | `0.0729` | `0.3725` | `0.1956` | `6.48` | `0.9772` | `0.0319` | **`0.0326`** | **`0.9765`** | **`4.40`** | `0.2500` |
| `M6_h5_den_film_s2027` | `0.1128` | `0.3440` | `0.3279` | `6.70` | `0.9367` | `0.0436` | **`0.0461`** | **`0.9451`** | **`4.58`** | `0.7500` |
| `M6_h5_den_film_s2028` | `0.0832` | `0.3502` | `0.2377` | `6.82` | `0.9939` | `0.0416` | **`0.0469`** | **`0.8862`** | **`4.66`** | `0.0000` |

Read two columns side by side to see the Goodhart effect: `M6_s2026` cut Zendo raw `pred_mse` to `0.0319`, yet its Zendo `id_mse` collapsed `10.2×` compared to `M2_s2026` (`0.3313 -> 0.0326`), leaving `norm_mse = 0.9765` because the FiLM modulation compressed Zendo vectors down to radius `4.40` while Crafter held `6.48`. Because SIGReg computes normality across the mixed batch, Crafter's `94.5%` share satisfied the batch norm target while Zendo shrank inside the ball. All three `M2` seeds achieved `1.0000` within-action feasibility AUROC (`wAU`) on Crafter across `7` mixed actions, confirming the isolated predictor learned real action-conditioned feasibility separation. (Zendo `wAU` has only `1` mixed action in the `250`-row slice, so single-slice Zendo `wAU` values are noisy and should not be over-interpreted.)

## 4. Unconfounded `g15-01` Evaluation Matrices (`EXP-2026-12-22-009` and `-010`)

All sweeps ran on `g15-01` (`RTX 3050 Ti Mobile`, `amd-pstate-epp=performance`, `100–104 MiB` peak VRAM, `0 MiB` idle VRAM verified post-exit) using fresh seeds starting at `base_seed = 300`. Note on telemetry scope: `gpu_telemetry.csv` exists for all eleven Wave 4A sweeps (`13.83–14.35 W` mean power, `15.53 W` peak, `38.5–45.4 °C` mean / `55.8 °C` peak temp; `01_m0_clean_audit` recorded a brief `210–1350 MHz` startup ramp while `02..06b` held `1350 MHz` continuously; sampled VRAM ended at `100–104 MiB` before process exit). The three `48`-seed confirmation directories (`07a`–`07c`) do not include `gpu_telemetry.csv` files in the published bundle.

### Wave 4A: Eleven `24`-Seed Sweeps (`33,408` Episodes, `9,602,631` Batch Calls, `6,374.6s` Wall)

All solve counts below are at max budget `b = 256` (`192` episodes/arm, `24` `WoodTable` episodes/arm). `DNOE` denotes `DENOISER_NO_ENERGY` (`0` where `ckpt.denoiser_weight == 0.0` skipped that arm in `neural_cli.rs:170`).

| Sweep | Wall (`s`) | `B0` WT | `A3` WT | `D1` WT | `D2` WT | `NO_E` WT | `DNOE` WT | `POT` WT | `A3` OOD/ep | Dis. Stops | Key `H2` (`A3 vs A2`) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `01_m0_clean_audit` | `346.9` | `2/24` | `1/24` | `2/24` | `1/24` | `3/24` | `-` | `3/24` | `36.18` | `0` | `+1.71%`, `p_raw=0.0615`, `p_holm=1.000` |
| `02_m1_1step_subgoal` | `376.0` | `15/24` | `8/24` | `2/24` | `8/24` | `6/24` | `-` | `3/24` | `103.86` | `0` | `+3.78%`, `p_raw=0.0300`, `p_holm=0.870` |
| `03a_m2_iso_current` | `542.0` | `5/24` | `4/24` | `1/24` | `4/24` | `2/24` | `4/24` | `0/24` | `0.00` | `0` | `+3.21%`, `p_raw=0.0640`, `p_holm=1.000` |
| `03b_m2_iso_terminal` | `564.9` | `5/24` | `3/24` | `1/24` | `3/24` | `2/24` | `4/24` | `1/24` | `0.01` | `0` | `+3.77%`, `p_raw=0.0075`, `p_holm=0.240` |
| `03c_m2_iso_subgoal_pot` | `571.3` | `6/24` | `5/24` | `0/24` | `5/24` | `2/24` | `4/24` | `4/24` | `0.03` | `0` | `+5.46%`, `p_raw=0.0055`, `p_holm=0.176` |
| `03d_m2_iso_ensemble_n5` | `663.6` | `0/24` | `0/24` | `0/24` | `0/24` | `2/24` | `4/24` | `4/24` | `0.00` | `206,880` | collapsed (`EM-008`) |
| `04_m3_h10_subgoal_pot` | `577.3` | `5/24` | `3/24` | `2/24` | `3/24` | `1/24` | `1/24` | `2/24` | `0.00` | `0` | **`+4.44%`, `p_raw=0.0015`, `p_holm=0.045`** |
| `05a_m4_crafter_spec` | `585.1` | `12/24` | `2/24` | `1/24` | `2/24` | `3/24` | `1/24` | `3/24` | `0.00` | `0` | `+4.14%`, `p_raw=0.0235`, `p_holm=0.705` |
| `05b_m5_zendo_spec` | `592.9` | `0/24` | `0/24` | `0/24` | `0/24` | `0/24` | `0/24` | `0/24` | `0.00` | `0` | `-0.71%`, `p_raw=0.3398`, `p_holm=1.000` |
| `06a_m6_film_subgoal_pot` | `721.2` | `8/24` | `6/24` | `0/24` | `6/24` | `3/24` | `3/24` | `1/24` | `0.00` | `0` | `+2.91%`, `p_raw=0.0375`, `p_holm=1.000` |
| `06b_m6_film_ensemble_n5` | `833.4` | `0/24` | `0/24` | `0/24` | `0/24` | `3/24` | `3/24` | `1/24` | `0.00` | `206,899` | collapsed (`EM-008`) |

Note on `03a -> 03b -> 03c`: switching the `M2` potential-denoiser anchor from current state to terminal goal to symbolic subgoal target raised `POTENTIAL_DENOISER` `WoodTable` solves monotonically (`0/24 -> 1/24 -> 4/24`). In `03a–03c`, `DENOISER_NO_ENERGY` hit `4/24` versus `NO_ENERGY` `2/24`. Across `03d` and `06b`, the three `ControlMode::NoEnergy` arms (`NO_ENERGY`, `DENOISER_NO_ENERGY`, `POTENTIAL_DENOISER`) matched `03c` and `06a` exactly because `crates/smcts-harness/src/neural_cli.rs:221-225` passes an empty ensemble slice (`&[]`) whenever `control_mode != ControlMode::Neural`.

### High-Power `48`-Seed Confirmation Sweeps (`18,048` Episodes, `4,985,520` Batch Calls, `3,323.0s` Wall)

At `b = 256` (`384` episodes/arm, `48` `WoodTable`, `192` Zendo; `SP = IP = SH = 0/48` on every neural arm; `ORACLE = 384/384`; `RANDOM = 73/384` with `WT = 0/48, Z = 73/192`; `norm_cap = p99_norm.max(12.0)` equals `20.98` for `M1` and `12.0` for `M2` and `M6` per `neural_eval.rs:114`):

| Arm (`b=256`) | `07a` `M1` (1-step) | `07b` `M2` (`H=5` iso) | `07c` `M6` (`H=5` FiLM) |
|---|---:|---:|---:|
| `B0` | `39/384` (WT `25/48`, OOD `91.41`) | `26/384` (WT `10/48`, OOD `0.10`) | `31/384` (WT `14/48`, OOD `0.00`) |
| `B1` | `28/384` (WT `14/48`, OOD `98.91`) | `29/384` (WT `11/48`, OOD `0.013`) | `29/384` (WT `13/48`, OOD `0.00`) |
| `A2` | `23/384` (WT `9/48`, ceg `0.18`) | `21/384` (WT `5/48`, ceg `0.54`) | `29/384` (WT `11/48`, ceg `0.38`) |
| `A1` / `A3` / `C2` / `D2` | `27/384` (WT `13/48`, OOD `75.73`) | `23/384` (WT `7/48`, OOD `0.016`) | `26/384` (WT `8/48`, OOD `0.00`) |
| `C1` | `25/384` (WT `11/48`, OOD `75.73`) | `24/384` (WT `8/48`, OOD `0.005`) | `21/384` (WT `3/48`, OOD `0.00`) |
| `D1` | `11/384` (WT `2/48`, OOD `64.36`) | `17/384` (WT `0/48`, OOD `0.008`) | `13/384` (WT `0/48`, OOD `0.00`) |
| `D2_ANNEALED` | `16/384` (WT `6/48`, OOD `65.08`) | `21/384` (WT `5/48`, OOD **`5.914`**) | `23/384` (WT `7/48`, OOD `0.00`) |
| `NO_ENERGY` | `22/384` (WT `12/48`, OOD `69.86`) | `16/384` (WT `6/48`, OOD **`1.469`**) | `20/384` (WT `8/48`, OOD `0.00`) |
| `DENOISER_NO_ENERGY` | not run (`denoiser_w=0`) | `21/384` (WT `5/48`, OOD `0.010`) | `19/384` (WT `4/48`, OOD `0.00`) |
| `POTENTIAL_DENOISER` | `22/384` (WT `10/48`, OOD `58.83`) | `23/384` (WT `7/48`, OOD `0.000`) | `15/384` (WT `3/48`, OOD `0.00`) |
| `H2` (`A3 vs A2`) | `+3.54%` [`+1.45%`, `+5.86%`], `p_raw=0.0045`, `p_holm=0.1304` | `+2.63%` [`+0.85%`, `+4.81%`], `p_raw=0.0100`, `p_holm=0.2999` | `+2.44%` [`+0.48%`, `+4.40%`], `p_raw=0.0145`, `p_holm=0.4203` |
| `H4-pareto` (`D2_ANN vs D1`) | `+0.78%`, `p_raw=0.2584`, `p_holm=1.000` | `+0.52%`, `p_raw=0.5052`, `p_holm=1.000` | `+1.48%`, `p_raw=0.0065`, `p_holm=0.1949` |
| `H4-pareto` (`D2_ANN vs D2`) | `-2.00%`, `p_raw=0.0390`, `p_holm=1.000` | `0.00%`, `p_raw=1.000`, `p_holm=1.000` | `-0.61%`, `p_raw=0.3063`, `p_holm=1.000` |
| `N1` (`A3 vs RANDOM`) | `-6.25%`, `p_holm=0.0165` (`falsified`) | `-6.77%`, `p_holm=0.0170` (`falsified`) | `-6.08%`, `p_holm=0.0170` (`falsified`) |

Four findings locked in cleanly at `48` seeds:

- **Radial chi-squared regularization eliminated latent explosions.** Comparing `07a` (`M1`) to `07b` (`M2`), `A3` OOD events dropped from `75.732` to `0.0156` per episode (`4,847×` reduction; `C1` dropped `14,540.5×` from `75.732` to `0.0052`) even though `M2` was judged against a tighter `norm_cap` (`12.0` vs `20.98`). Meanwhile, `M6`'s `0.000` OOD/ep was trivially aided by its collapsed Zendo radius (`4.40` vs `12.0`).
- **One outlier seed drove the `07b` `D2_ANNEALED` and `NO_ENERGY` OOD spikes.** On `07b`, `seed = 319` produced `2,262` of `2,271` total `D2_ANNEALED` OOD events (`99.6%`, `754` each on `WoodTable`, `StonePickaxe`, and `IronPickaxe`) and `561` of `564` total `NO_ENERGY` OOD events (`99.5%`, `187` each). Removing `seed = 319` leaves `M2` near zero across every arm.
- **Grounded energy beat unanchored repulsion on Crafter.** Across all three models, `D2` solved more `WoodTable` episodes than `D1` (`13 vs 2`, `7 vs 0`, `8 vs 0`) under identical `p99_norm` caps and single-padded `L_inf` conformal shells. On `M1`, `D2_ANNEALED` regressed against fixed `D2` (`6/48` vs `13/48` WT; `-2.00%` overall, `p_raw = 0.0390`).
- **`A3` beat `A2` consistently but hit empty-slot Holm inflation in `report.rs`.** Every confirmation sweep kept `ci_low > 0` (`p_raw = 0.0045–0.0145`) and avoided `A2`'s spurious CEGAR splits (`0.00` vs `0.18–0.54`). Meanwhile, `A1` and `A3` stayed bit-identical (`0/384` difference across `07a`–`07c`), showing two-tiered `R-` was never exercised differently from append-only `R-` under the current conflict rate. Note also that `POTENTIAL_DENOISER` is not energy-free: `neural_eval_score.rs:52-63` sets `manifold_weight = 0.0` while keeping `grounded = true` and evaluating `e_rep + 0.5 * goal_dist`.

## 5. Three Discovered Failure Modes (Root Mechanisms)

### Failure Mode 1 — FiLM Shared-Core Latent Shrinkage (`EM-007`)

In `M6`, one `sigreg_epps_pulley_loss` penalty ran over the combined batch (`94.5%` Crafter, `5.5%` Zendo; `crates/smcts-jepa/src/neural_train.rs:141-142`), and `radial_chi_sq_tail_loss` (`crates/smcts-jepa/src/neural_loss.rs:54-60`) is a **one-sided upper hinge** (`max(0, ||z||^2 - 64)`) with zero lower bound on latent radius. The domain-conditioned FiLM scale layer could minimize Zendo's squared prediction residual directly by contracting Zendo latent norms to `4.40` (`||z||^2 = 19.36 << 64`) while letting Crafter hold `6.48` to satisfy the global batch norm target. Because MSE is quadratic in latent scale, a `1.65×` radius shrink suppresses `id_mse` quadratically and creates a fake `2×` validation win that hides near-zero relative dynamics skill (`norm_mse = 0.9765`).

### Failure Mode 2 — Ensemble Latent-Rotation Mismatch (`EM-008`)

In `crates/smcts-harness/src/neural_eval.rs:137-155`, `neural_cem_plan` encodes `z_curr` using `inp.backend`, then feeds that exact `z_batch` straight into each `peer.predict_batch_domain` and compares raw `z_next` outputs across models. Because isotropic Gaussian regularization (`N(0, I_64)`) is rotation-invariant, independently seeded models learn unrelated orthogonal bases. Feeding model A's latent vector to model B produces pure coordinate-frame noise, tripping `disagreement_stop = true` on step `0` (`206,880` and `206,899` times) and starving Crafter rollouts before they can move (`WT = 0/24`). The three `ControlMode::NoEnergy` controls stayed untouched because `crates/smcts-harness/src/neural_cli.rs:221-225` passed them an empty ensemble slice (`&[]`).

### Failure Mode 3 — Horizon, Value, CEGAR, Reporting, and Zendo `R-` Masking Bottlenecks (`EM-009`)

1. **Missing multi-step value head.** Even when `M2` predicts feasible single actions accurately (`wAU = 1.000`), short CEM horizons (`H = 5` in Crafter, `H = 2` in Zendo) paired with a simple sigmoid progress average cannot bridge sparse multi-stage tool chains (`WoodTable -> WoodPickaxe -> StonePickaxe -> IronPickaxe`), keeping `SP/IP/SH = 0/48`.
2. **No discrete `R-` action mask in Zendo CEM.** In `crates/smcts-harness/src/zendo_policy.rs:50-55`, `(a0 * 17 + a1)` maps uniformly onto the `66` rules, while `neural_zendo.rs` only passes continuous latent `ExclusionBox` regions into `neural_cem_plan`. When the verifier rejects a rule index, the solver learns a propositional conflict, yet CEM keeps re-sampling the same rejected `(a0, a1)` pair. Uniform random guessing never gets stuck in an unmasked attractor and wins `73/192` vs `14–18/192`.
3. **Dormant CEGAR, depth-0 blocking in `C1`, and two-tiered `R-`.** With `M2`'s calibrated radii and `0.016` OOD/ep, `A3` never hit mixed-witness entanglement thresholds (`mean_cegar_splits = 0.00`), leaving `C2` inactive and `A1 == A3` on every sweep (`0/384` differences). `C1` still diverged from `C2` (`133` episodes in `07a`, `175` in `07b`, `176` in `07c`) because `crates/smcts-harness/src/core_loop.rs:130` checks `q_cell.depth >= config.cegar_d_max()`: `C1` (`d_max = 0`) hard-blocks every excluded cell immediately, whereas `C2`/`A3` (`d_max = 4`) leaves unsplit depth-0 cells soft-repulsed.
4. **Empty-slot Holm-Bonferroni inflation and partial downgrade in `report.rs`.** `crates/smcts-harness/src/report.rs:261-270` applies Holm-Bonferroni across all `33–34` non-`H0` evaluations, including `18` zero-cluster Phase 0 `epsilon != 0.0` placeholders (`n_clusters == 0`, `p_raw = 1.0`). That inflates `H2`'s multiplier from `11–12×` to `29–30×` (`07a` `H2`: `p_raw = 0.0045` -> `p_holm = 0.1304`, vs `~0.0495` on the `15` active tests alone; `04_m3`: `0.0450` vs `~0.0180`). In addition, lines `265–270` only downgrade `N1`, `N2`, and `N3` when `p_holm >= 0.05`, leaving `H2` and `H4-pareto` marked `supported` inside `report.json` even when `p_holm >= 0.05`.

## 6. Phase 1-B and Phase 2 Design Blueprint

1. **Learned `V(z, subgoal)` critic head.** Add a goal-conditioned value head trained with discounted temporal-difference or Monte Carlo return-to-go on harvested trajectories (`V(z_t, z_goal)`), replacing the raw linear `PROGRESS_SLICE` sigmoid in `score_cem_candidate`. Keep `R+` subgoal selection symbolic so the critic only ranks paths within a verifier-checked milestone segment (`StonePickaxe`, `IronPickaxe`, `SurvivalHazard`).
2. **Shared-encoder or output-space ensemble disagreement.** Fix `EM-008` in one of two clean ways: either (a) freeze a single shared encoder and train `K >= 3` independent predictor heads inside its common `R^64` frame, or (b) encode each peer from raw `obs_input` and measure disagreement in a shared canonical output space (projected delta `obs` / reward / feasibility probabilities, or Procrustes-aligned `d_cal` coordinates) calibrated on `d_cal.jsonl` quantiles.
3. **Discrete `R-` conflict masking inside Zendo CEM.** Pass the solver's set of refuted Zendo rule indices (`ActionId(30..96)`) directly into `neural_cem_plan` as a hard probability mask over joint `(a0, a1)` slots, zeroing out refuted rules before sampling and renormalizing. That converts symbolic refutation (`R-`) from a post-hoc loop counter into immediate sample-space pruning, eliminating re-guesses and testing whether neural Zendo beats `RANDOM` (`73/192`) once freed from loops.
4. **Two-sided per-domain variance floor and scale-invariant gate.** Whenever training a multi-domain or FiLM model, replace the one-sided upper hinge in `radial_chi_sq_tail_loss` with a **two-sided** radial/variance anchor computed **per `domain_id` slice** (never pooled across an imbalanced `94/6` batch) and gate model selection on `norm_mse = pred_mse / id_mse` plus per-domain `wAU`, not raw `val_pred_mse`.
5. **Clean statistical reporting and energy isolation.** Filter `n_clusters == 0` placeholders out of `apply_holm_bonferroni` in `report.rs`, apply the `p_holm >= 0.05` downgrade uniformly across all non-`H0` hypotheses (not only `N1`–`N3`), separate the primary confirmatory family (`H1`, `H2`, `H4`, `N1`, `N2` at `b = 256`) from exploratory tables, and decouple `POTENTIAL_DENOISER` from `e_rep + 0.5 * goal_dist` in `neural_eval_score.rs:52-63` so potential shaping is tested cleanly without residual repulsion.

## 7. Phase 1-A.2 Remediation Results & Sealed `500..547` Confirmation (`EXP-2026-12-23-012` – `014`)

Executed under locked protocol `P1`–`P5` on strictly fresh seeds (`harvest: 30000..30543` with `copied_transitions == 0`, `dev: 400..447`, `sealed: 500..547`) across PR #40 (`660cc00927b7`), PR #41 (`2f884aa56430`), and PR #42 (`00f25227904c`). HF artifacts: [`kmosoti/smcts-datasets/phase1a-remediation`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/6645d2dbd457b3baaa090fc7883a9f886a07a2e5/phase1a-remediation) and [`kmosoti/smcts-jepa/phase1a-remediation`](https://huggingface.co/kmosoti/smcts-jepa/tree/1aa4941d6a4913bcbdb89d74fc2ed63d95f6886d/phase1a-remediation).

### Single-Factor 3-Seed Training Ladder (`EXP-2026-12-23-013`, `B0` Crafter Dev `400..447`)

| Rung | Config (`H`, `noise`, `radial`) | `B0` Sum `/864` | Mean ± Std `/288` | Per-Task `[GW/WT/WP/SP/IP/SH]` | `c_wAU` | `c_mse` | `z_mse` |
|---|---|---:|---:|---|---:|---:|---:|
| `r0` | `1, 0.0, 0.0` | `139` | `46.33 ± 18.15` | `[65/63/9/1/0/1]` | `0.901 ± 0.071` | `0.367 ± 0.127` | `0.573 ± 0.016` |
| `r1` | `5, 0.0, 0.0` | `16` | `5.33 ± 9.24` | `[16/0/0/0/0/0]` | `0.591 ± 0.140` | `0.962 ± 0.067` | `1.057 ± 0.138` |
| `r2` | `1, 0.03, 0.0` | `132` | `44.00 ± 12.29` | `[64/62/6/0/0/0]` | `0.881 ± 0.040` | `0.401 ± 0.101` | `0.555 ± 0.021` |
| **`r3`** | **`1, 0.0, 0.05`** | **`189`** | **`63.00 ± 5.57`** | **`[90/85/10/1/0/3]`** | **`0.936 ± 0.013`** | **`0.211 ± 0.021`** | **`0.515 ± 0.019`** |

- **`EM-010`:** `r1` reached `100.0%` rollout-window coverage (`208,013/208,013`) yet exploded latent norms (`5,015.7`, `9.99`, `974,732.3`) without radial locking. `r3`'s two-sided per-domain radial lock kept norms at `7.76–8.11 ± 0.35–0.47`, boosting `B0` solves `+36%` and cutting 3-seed variance `>3×`. Selected **`CKPT_PRIMARY = r3_s2028`** (`combined_cal_norm_mse = 0.343253`, `sha256 = 08962b64…`).
- **PR #42 harness fixes caught on dev `400..447` before touching `500..547`:** (1) `S2_EXCL` was wired to `B0` (`core_clauses = 0.0`); rewired to `A3` `R-` (`core_clauses = 33.45`); (2) `untrained_backend` ran on CPU under `--cuda`; moved to `NeuralBurnRuntime`; (3) `RefutedOnly` masked refuted `SubmitRule(25..91)` without masking tried `TestKoan(0..25)` probes, and `neural_zendo.rs` double-charged `failed_attempts += 1` on top of `env.step_count += 1`.

### Clean Dev `400..447` (`S_WIN = B0` Locked) & One-Shot Sealed `500..547` (`EXP-2026-12-23-014`)

| Domain & Arm (`b = 256`) | Dev `400..447` | Sealed `500..547` | Sealed Per-Task / Family | Sealed Mean Steps |
|---|---:|---:|---|---:|
| Crafter `B0` | `62/288` (`21.53%`) | `64/288` (`22.22%`) | `[30/29/5/0/0/0]` | `61.6` |
| Crafter `A3` | `59/288` (`20.49%`) | **`68/288` (`23.61%`)** | `[32/30/5/0/0/1]` | `64.4` |
| Crafter `S1_ANCHOR` / `S2_EXCL` / `S3_HINTS` | `65` / `62` / `63` | — | — | `65.4` / `66.8` / `65.6` |
| Crafter `RANDOM_STEP` | `0/288` (`0.00%`) | `7/288` (`2.43%`) | `[4/3/0/0/0/0]` | `37.4` |
| Crafter `B0_UNTRAINED` / `UNTRAINED` | `1` / `1` (`0.35%`) | `0` / `0` (`0.00%`) | `[0/0/0/0/0/0]` | `0.5` (`10,738` OOD/ep) |
| Zendo `B0_MASKED` | **`166/192` (`86.46%`)** | **`166/192` (`86.46%`)** | `[43/38/45/40]` | `34.0` |
| Zendo `A3_MASKED` | **`166/192` (`86.46%`)** | **`166/192` (`86.46%`)** | `[43/38/45/40]` | `33.9` |
| Zendo `RANDOM_MASKED` | `129/192` (`67.19%`) | `137/192` (`71.35%`) | `[34/37/32/34]` | `43.2` |
| Zendo `UNTRAINED_MASKED` | `107/192` (`55.73%`) | `107/192` (`55.73%`) | `[38/15/38/16]` | `42.7` |
| Zendo `CLUE_RANDOM` (oracle-filter ceiling) | `192/192` (`100.0%`) | `192/192` (`100.0%`) | `[48/48/48/48]` | `16.1` |

- **Sealed Zendo verdicts (`500..547`, `env == "zendo"`):** `B0_MASKED` and `A3_MASKED` beat `RANDOM_MASKED` (`+15.10 pp [+8.33, +21.88]`, `p_holm = 0.0125`, `w/l = 23/5`), `UNTRAINED_MASKED` (`+30.73 pp [+22.92, +38.54]`, `p_holm = 0.0125`, `w/l = 34/3`), and unmasked `B0`/`A3` (`+71.88/+74.48 pp`, `p_holm = 0.0125`, `w/l = 48/0`) — **`supported`**.
- **Sealed Crafter verdicts (`500..547`, `env == "crafter"`):** `B0` beat `B0_UNTRAINED` (`+22.22 pp`, `p_holm = 0.0045`, `34/0`) and `RANDOM_STEP` (`+19.79 pp`, `p_holm = 0.0045`, `31/0`), and `A3` beat `UNTRAINED` (`+23.61 pp`, `p_holm = 0.0045`, `36/0`) — **`supported`**. `A3 vs B0` was `+1.39 pp [-3.47, +6.25]` (`p_holm = 1.0000`, `16/11`, **`inconclusive`**); `StonePickaxe` and `IronPickaxe` stayed `0/48`, motivating the gated Wave 4 (`Step 10`) `V(z, subgoal)` value critic.
