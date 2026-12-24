# Phase 1-D Findings: Full-Size Retrain on Repaired Teacher Labels

**Decision:** Phase 1-D **failed** preregistered Gate 4 (Zendo non-regression) for both training horizons (`H5` and `H20`). No new Phase 2 baseline checkpoint is locked. `t9_wide768_h5_sharp_vp_s2026` remains the reference checkpoint until the two defects diagnosed below are fixed on fresh seeds without tuning on `2100000..2100047`.

**Summary in plain English.** Fixing the Crafter teacher at full model size (width 768, 1.55M parameters, six models across two horizons and three seeds) worked better on Crafter than expected. Pure policy alone, with zero search, zero symbolic rulebook, and `11.2×` lower serialized wall time, jumped from `47/288` (`t9`) to `222–235/288` (`77.1%–81.6%`; 3-seed family means `79.9%` for `H5` and `79.2%` for `H20`). Every single seed beat `t9` with its locked planner (`200/288`), and `IronPickaxe` solves rose from `5/48` to `14–24/48` (`3.7×`). At full size, the old CEM planner actively hurt the retrained models even at `100%` rollout window coverage. Five-step and twenty-step training tied on Crafter (`p = 1.0`). What failed was Zendo: unmasked Zendo dropped from `136/192` (`t9`) to `108.3/192` (`H5`) and `124.7/192` (`H20`), and `H5` masked Zendo dropped from `192/192` to `188.0/192`. Two mechanistic defects were identified in the training pipeline (`EM-018` and `EM-017`). First, shorter solved Crafter episodes shrank `train.bin` by `29.6%`, which cut 10-epoch optimizer steps from `15,060` (`t9`) to `10,600` and coincided with higher `zendo_cal_norm_mse` across all six checkpoints (`0.312–0.352` vs `0.287`); whether restoring the step budget alone closes Gate 4 awaits a controlled rerun. Second, a state-decoded binary audit of `train.bin` established that `500,261` of `1,235,735` non-contrastive Crafter rows (`40.5%`, `376,995` when executed, and `837,233` of `1,966,657` = `42.6%` of all Crafter policy-loss rows including contrastive probes) carry infeasible `make_*` teacher labels caused by missing post-table wood/coal guards in `next_subgoal`, a zero-wood curriculum handoff (`st_mod == 1`), and `path_to_craft_iron` falling back to `Tile::Table` when no furnace is adjacent.

All runs used `develop@64a32a9b81c4` under the pre-committed rules in [phase1d-preregistration.md](phase1d-preregistration.md). Per-map binary outcomes for every model, planner, arm, and task live in [evidence/phase1d-outcomes.jsonl](evidence/phase1d-outcomes.jsonl).

## 1. Harvest Verification (`EXP-2026-12-24-024`)

Fresh binary shards (`base_seed = 2000000`: train `2000000..2002559`, val `2002560..2002687`, `d_cal` `2002688..2002943`) were harvested on GCP Spot (`c3-highcpu-22`, `570s`, `~$0.052`, `0` orphan VMs) with `--max-steps 160 --curriculum-prefixes --contrastive-negatives --format bin --workers 20` and uploaded to `kmosoti/smcts-datasets@8f6cab472d35edfcf11c71c7b05779e396fb2e32`.

| Split | Episodes | Transitions | Copied | Crafter | Zendo | `place_table` (feas) | `place_furnace` (feas) | `make_iron_pickaxe` (feas) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `train.bin` | `35,840` | `2,168,910` | `0` | `1,966,657` | `202,253` | `15,246` | `5,345` | `2,692` |
| `val.bin` | `1,280` | `66,518` | `0` | `56,431` | `10,087` | `679` | `113` | `38` |
| `d_cal.bin` | `2,560` | `133,073` | `0` | `112,680` | `20,393` | `1,365` | `191` | `62` |

Compared against `phase1b-data` (`3,083,298` train rows), repaired Crafter episodes solved sooner, shrinking `crafter_transitions` by `31.8%` (`2,882,691 -> 1,966,657`) while multiplying feasible `place_furnace` by `3.2×` (`1,650 -> 5,345`) and `make_iron_pickaxe` by `7.7×` (`349 -> 2,692`), with `1.01×` horizontal-to-vertical directional balance (`move_left=116,024`, `move_right=114,627`, `move_up=115,945`, `move_down=113,463`). Zendo rows stayed nearly constant (`202,253` vs `200,607`; `zendo_submit_rule` `10,115` vs `10,210`).

Direct inspection of `teacher_action` fields in `train.bin` confirmed `17,254` non-contrastive `place_table` labels (`12,702` executed feasibly, `0` infeasible executions) and `4,287` `place_furnace` labels (`3,327` executed feasibly, `0` infeasible executions), while exposing a separate defect (`EM-017`, Section 6).

## 2. Training Reports and Rollout Coverage (`EXP-2026-12-24-025`)

All six models trained on Colab `Tesla T4` (`15.4 GiB` VRAM, `12.7 GiB` RAM; `0` active assignments after teardown) using the exact recovered `t9` command from `/data/tmp/colab_p1b_round2.py` (`--epochs 10 --hidden 768 --batch-size 2048 --lr 1.5e-3 --cosine-lr --grad-clip 1.0 --core-mode modulated --rich-obs --action-rf --film-norm --bce-feas --neg-feas-weight 1.5 --lambda-moment 1.5 --denoiser-weight 0.10 --radial-tail-weight 0.05 --progress-boost 1.0 --ema-decay 0.99 --lambda-value 1.5 --lambda-policy 1.5 --rollout-batch 256`), with `--policy-rare-boost` and `--input-noise-mix` left off. Checkpoints live at `kmosoti/smcts-jepa@aaf9e7164889a2d5d671657d5911b406d4bb112b`.

| Model | `H` | Seed | `rollout_window_coverage` | Windows Used / Total | Final Loss | `val_pred_mse` | `c_nmse` | `z_nmse` | Comb `D_cal` MSE | `blk_auc` | `zsub_auc` | Mean Norm | Wall |
|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `p1d_h5_s2026` | `5` | `2026` | **`1.0000`** | `1,216,366 / 1,216,366` | `1.2974` | `0.0760` | `0.3134` | `0.3525` | `0.3330` | `0.99999` | `0.99573` | `7.984` | `1,179s` |
| `p1d_h5_s2027` | `5` | `2027` | **`1.0000`** | `1,216,366 / 1,216,366` | `1.3028` | `0.0751` | `0.3301` | `0.3127` | `0.3214` | `1.00000` | `0.99478` | `7.999` | `1,230s` |
| `p1d_h5_s2028` | `5` | `2028` | **`1.0000`** | `1,216,366 / 1,216,366` | `1.3212` | `0.0751` | `0.3255` | `0.3291` | `0.3273` | `0.99995` | `0.99500` | `7.950` | `1,183s` |
| `p1d_h20_s2026` | `20` | `2026` | **`1.0000`** | `892,814 / 892,814` | `1.3372` | `0.0805` | `0.3454` | `0.3447` | `0.3450` | `0.99998` | `0.99475` | `7.963` | `2,861s` |
| `p1d_h20_s2027` | `20` | `2027` | **`1.0000`** | `892,814 / 892,814` | `1.3091` | `0.0799` | `0.3444` | `0.3257` | `0.3350` | `0.99997` | `0.99006` | `7.945` | `2,604s` |
| `p1d_h20_s2028` | `20` | `2028` | **`1.0000`** | `892,814 / 892,814` | `1.3280` | `0.0837` | `0.3429` | `0.3117` | `0.3273` | `0.99999` | `0.99352` | `7.964` | `2,586s` |

Every checkpoint hit `rollout_window_coverage == 1.0`, kept latent norms tight (`7.95–8.00`), and retained near-perfect blocked-move AUROC (`>= 0.99995`). Both calibration normalized MSEs rose relative to `t9` (`c_nmse = 0.1672`, `z_nmse = 0.2867`) even though raw `val_pred_mse` improved (`0.0751–0.0837` vs `t9`'s `0.0908`): `z_nmse` rose to `0.3117–0.3525` (`EM-018`), while `c_nmse` roughly doubled (`0.3134–0.3454`) because static infeasible `make_*` loops in `d_cal.bin` (`EM-017`, `29.7%` of non-contrastive Crafter calibration rows) have `next_obs == obs` and shrink the identity-baseline denominator `||z_t - z_{t+1}||^2` in `train_calib.rs:148`.

## 3. Crafter Evaluation on 48 Fresh Maps (`2100000..2100047`, `EXP-2026-12-24-026`)

Evaluated on `g15-01` (`RTX 3050 Ti Mobile`, `0 MiB` idle VRAM post-run) with locked Phase 1-C flags (`--core-mode modulated --exec-mode receding --potential-shaping --target-anchor none --value-weight 2.0 --policy-weight 0.95 --feas-log-weight 0.2 --max-budget 256 --arms B0,A3`). `t9` and the first five twins ran serialized at `1350 MHz` (`42.1–45.7s` policy wall clock, mean `43.6s` vs `488.2s` for `t9` `cem-5` = `11.2×` speedup); `p1d_h20_s2028` ran its four independent evaluations concurrently with unlocked GPU boost clocks (identical flags, deterministic CPU seeds, and schemas; `86.1s` policy wall clock under GPU sharing, so its timings are not directly comparable to serialized runs). Raw bundles live at `kmosoti/smcts-datasets@977ac4b75b78cf206f5d8413584a18bbb63a2745`.

### Per-Seed and Per-Task Solves (`/48` per task, `/288` total)

| Model | Planner | Arm | Total (`/288`) | Rate | `GW` | `WT` | `WP` | `SP` | `IP` | `SH` | Mean Steps | Mean Evals |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `t9` | `cem-5` | `A3` | `200` | `69.4%` | `48` | `45` | `44` | `33` | `5` | `25` | `101.4` | `53,084` |
| `t9` | `cem-5` | `B0` | `201` | `69.8%` | `48` | `46` | `45` | `31` | `5` | `26` | `98.6` | `51,983` |
| `t9` | `policy` | `B0` | `47` | `16.3%` | `47` | `0` | `0` | `0` | `0` | `0` | `159.9` | `0` |
| `t9` | `policy` | `A3` | `48` | `16.7%` | `48` | `0` | `0` | `0` | `0` | `0` | `162.1` | `0` |
| `p1d_h5_s2026` | `policy` | `B0` / `A3` | **`235`** / `235` | `81.6%` / `81.6%` | `48` / `47` | `47` / `47` | `47` / `48` | `46` / `45` | **`24`** / `23` | `23` / `25` | `55.9` / `62.6` | `0` |
| `p1d_h5_s2026` | `cem-5` | `B0` / `A3` | `206` / `211` | `71.5%` / `73.3%` | `48` / `48` | `48` / `48` | `41` / `43` | `36` / `37` | `6` / `7` | `27` / `28` | `90.8` / `89.1` | `49,423` / `47,320` |
| `p1d_h5_s2026` | `cem-20` | `B0` / `A3` | `193` / `207` | `67.0%` / `71.9%` | `48` / `47` | `47` / `47` | `24` / `40` | `42` / `44` | `10` / `7` | `22` / `22` | `77.2` / `78.8` | `200,013` / `179,778` |
| `p1d_h5_s2027` | `policy` | `B0` / `A3` | **`226`** / `232` | `78.5%` / `80.6%` | `48` / `48` | `47` / `47` | `47` / `47` | `46` / `47` | **`16`** / `17` | `22` / `26` | `58.5` / `62.7` | `0` |
| `p1d_h5_s2027` | `cem-5` | `B0` / `A3` | `208` / `211` | `72.2%` / `73.3%` | `47` / `47` | `48` / `48` | `48` / `48` | `29` / `33` | `10` / `10` | `26` / `25` | `81.3` / `82.3` | `43,326` / `43,344` |
| `p1d_h5_s2027` | `cem-20` | `B0` / `A3` | `216` / `206` | `75.0%` / `71.5%` | `48` / `48` | `48` / `48` | `44` / `48` | `44` / `38` | `8` / `5` | `24` / `19` | `73.1` / `74.7` | `180,196` / `171,676` |
| `p1d_h5_s2028` | `policy` | `B0` / `A3` | **`229`** / `228` | `79.5%` / `79.2%` | `47` / `47` | `47` / `47` | `47` / `48` | `44` / `44` | **`18`** / `17` | `26` / `25` | `54.1` / `61.8` | `0` |
| `p1d_h5_s2028` | `cem-5` | `B0` / `A3` | `211` / `208` | `73.3%` / `72.2%` | `48` / `48` | `48` / `48` | `47` / `47` | `36` / `33` | `8` / `8` | `24` / `24` | `78.4` / `81.2` | `42,199` / `42,758` |
| `p1d_h5_s2028` | `cem-20` | `B0` / `A3` | `208` / `221` | `72.2%` / `76.7%` | `46` / `48` | `48` / `47` | `46` / `46` | `36` / `40` | `7` / `8` | `25` / `32` | `70.9` / `70.1` | `174,853` / `158,213` |
| `p1d_h20_s2026` | `policy` | `B0` / `A3` | **`230`** / `231` | `79.9%` / `80.2%` | `48` / `48` | `48` / `48` | `48` / `48` | `45` / `45` | **`18`** / `18` | `23` / `24` | `57.2` / `62.3` | `0` |
| `p1d_h20_s2026` | `cem-5` | `B0` / `A3` | `215` / `208` | `74.7%` / `72.2%` | `48` / `48` | `48` / `48` | `45` / `43` | `44` / `42` | `6` / `4` | `24` / `23` | `79.2` / `81.8` | `41,131` / `42,277` |
| `p1d_h20_s2026` | `cem-20` | `B0` / `A3` | `204` / `206` | `70.8%` / `71.5%` | `47` / `48` | `48` / `48` | `40` / `44` | `41` / `42` | `2` / `2` | `26` / `22` | `73.6` / `73.9` | `183,636` / `167,360` |
| `p1d_h20_s2027` | `policy` | `B0` / `A3` | **`232`** / `230` | `80.6%` / `79.9%` | `48` / `48` | `48` / `48` | `48` / `48` | `43` / `43` | **`21`** / `20` | `24` / `23` | `55.0` / `62.3` | `0` |
| `p1d_h20_s2027` | `cem-5` | `B0` / `A3` | `223` / `223` | `77.4%` / `77.4%` | `48` / `47` | `47` / `47` | `48` / `48` | `42` / `42` | `8` / `9` | `30` / `30` | `72.3` / `73.4` | `37,507` / `37,466` |
| `p1d_h20_s2027` | `cem-20` | `B0` / `A3` | `205` / `204` | `71.2%` / `70.8%` | `48` / `48` | `48` / `48` | `41` / `42` | `37` / `39` | `7` / `4` | `24` / `23` | `70.0` / `73.5` | `174,187` / `167,671` |
| `p1d_h20_s2028` | `policy` | `B0` / `A3` | **`222`** / `230` | `77.1%` / `79.9%` | `47` / `47` | `47` / `47` | `45` / `45` | `44` / `44` | **`14`** / `19` | `25` / `28` | `55.5` / `62.1` | `0` |
| `p1d_h20_s2028` | `cem-5` | `B0` / `A3` | `213` / `212` | `74.0%` / `73.6%` | `47` / `46` | `48` / `48` | `46` / `47` | `39` / `41` | `10` / `8` | `23` / `22` | `78.1` / `78.9` | `41,264` / `40,918` |
| `p1d_h20_s2028` | `cem-20` | `B0` / `A3` | `215` / `219` | `74.7%` / `76.0%` | `47` / `48` | `48` / `48` | `43` / `43` | `40` / `39` | `11` / `15` | `26` / `26` | `70.6` / `71.6` | `168,311` / `158,671` |

### Paired 48-Map Exact Two-Sided Sign Tests (Crafter)

| Comparison | Score A vs B (`/288`) | Maps `w / l / t` | Exact Two-Sided `p` | Interpretation |
|---|---:|---|---:|---|
| `H5` policy `B0` (3-seed mean) vs `t9` `cem-5 A3` | `230.00` vs `200` | `31 / 13 / 4` | `9.56e-3` | Policy alone significantly beats `t9` + planner |
| `H20` policy `B0` (3-seed mean) vs `t9` `cem-5 A3` | `228.00` vs `200` | `27 / 14 / 7` | `5.96e-2` | `+28.0` solves; every seed `+22..+32` above `t9` |
| `H5` / `H20` policy `A3` vs `t9` `cem-5 A3` (sensitivity) | `231.67` / `230.33` vs `200` | `33 / 14 / 1` / `30 / 14 / 4` | `7.94e-3` / `2.26e-2` | Both families significantly beat `t9` + planner on `A3` |
| `H5` / `H20` policy `B0` vs `t9` `cem-5 B0` (sensitivity) | `230.00` / `228.00` vs `201` | `31 / 12 / 5` / `29 / 11 / 8` | `5.40e-3` / `6.43e-3` | Both families significantly beat `t9` `cem-5 B0` |
| `H5` / `H20` policy `B0` vs `t9` policy `B0` | `230.00` / `228.00` vs `47` | `48 / 0 / 0` | `7.11e-15` | Repairing labels transforms the policy on every map |
| `p1d_h5_s2026` policy `B0` vs `t9` `cem-5 A3` / `B0` | `235` vs `200` / `201` | `25 / 5 / 18` / `26 / 4 / 18` | `3.25e-4` / `5.95e-5` | Individual `H5` seed beats `t9` + planner (`48/0/0` vs `t9` policy) |
| `p1d_h5_s2027` policy `B0` vs `t9` `cem-5 A3` / `B0` | `226` vs `200` / `201` | `25 / 9 / 14` / `22 / 7 / 19` | `9.04e-3` / `8.13e-3` | Individual `H5` seed beats `t9` + planner (`48/0/0` vs `t9` policy) |
| `p1d_h5_s2028` policy `B0` vs `t9` `cem-5 A3` / `B0` | `229` vs `200` / `201` | `27 / 13 / 8` / `26 / 11 / 11` | `3.85e-2` / `2.01e-2` | Individual `H5` seed beats `t9` + planner (`48/0/0` vs `t9` policy) |
| `p1d_h20_s2026` policy `B0` vs `t9` `cem-5 A3` / `B0` | `230` vs `200` / `201` | `25 / 10 / 13` / `26 / 12 / 10` | `1.67e-2` / `3.36e-2` | Individual `H20` seed beats `t9` + planner (`48/0/0` vs `t9` policy) |
| `p1d_h20_s2027` policy `B0` vs `t9` `cem-5 A3` / `B0` | `232` vs `200` / `201` | `24 / 7 / 17` / `26 / 7 / 15` | `3.33e-3` / `1.32e-3` | Individual `H20` seed beats `t9` + planner (`48/0/0` vs `t9` policy) |
| `p1d_h20_s2028` policy `B0` vs `t9` `cem-5 A3` / `B0` | `222` vs `200` / `201` | `22 / 10 / 16` / `23 / 12 / 13` | `5.01e-2` / `8.95e-2` | `+22` solves (`47/0/1`, `p = 1.42e-14` vs `t9` policy) |
| `H20` vs `H5` (policy `B0`) | `228.00` vs `230.00` | `20 / 20 / 8` | `1.000` | Exact tie |
| `H20` vs `H5` (`cem-5 A3` / `cem-5 B0`) | `214.33` vs `210.00` / `217.00` vs `208.33` | `22 / 16 / 10` / `29 / 12 / 7` | `0.418` / `1.15e-2` | Tie on `A3`; `H20` higher on `B0` `cem-5` |
| `H20` vs `H5` (`cem-20 A3` / `cem-20 B0`) | `209.67` vs `211.33` / `208.00` vs `205.67` | `18 / 19 / 11` / `18 / 16 / 14` | `1.000` / `0.864` | Tie on both `A3` and `B0` |
| Matched CEM (`H20@20` vs `H5@5`, `A3`) | `209.67` vs `210.00` | `21 / 17 / 10` | `0.627` | Longer horizon wins zero extra games |
| `H5` `cem-5` vs `policy B0` (`A3` / `B0`) | `210.00` / `208.33` vs `230.00` | `10 / 32 / 6` / `6 / 33 / 9` | `9.41e-4` / `1.43e-5` | **Old CEM hurts** (`-20.0` / `-21.7` solves) |
| `H5` `cem-20` vs `policy B0` (`A3` / `B0`) | `211.33` / `205.67` vs `230.00` | `9 / 29 / 10` / `7 / 32 / 9` | `1.66e-3` / `7.03e-5` | **Old CEM hurts** (`-18.7` / `-24.3` solves) |
| `H20` `cem-5` vs `policy B0` (`A3` / `B0`) | `214.33` / `217.00` vs `228.00` | `13 / 27 / 8` / `16 / 25 / 7` | `3.85e-2` / `0.211` | **Old CEM hurts on `A3`** (`-13.7`); directional `-11.0` on `B0` |
| `H20` `cem-20` vs `policy B0` (`A3` / `B0`) | `209.67` / `208.00` vs `228.00` | `6 / 32 / 10` / `8 / 31 / 9` | `2.43e-5` / `2.94e-4` | **Old CEM hurts** (`-18.3` / `-20.0` solves) |
| Policy `A3` vs `B0` (`H5` / `H20`, exploratory) | `231.67` vs `230.00` / `230.33` vs `228.00` | `9 / 5 / 34` / `9 / 4 / 35` | `0.424` / `0.267` | Small directional `R-` mask lift on policy, not significant |

At full size and `100%` rollout coverage, the old CEM planner no longer ties the policy (as it did on small width-256 models over four tasks in [phase2-planning-horizon.md](phase2-planning-horizon.md)). Instead, CEM cuts `IronPickaxe` solves by more than half (`19.3 -> 6.7–8.3/48` in `H5`; `17.7 -> 7.0/48` in `H20`) and degrades `StonePickaxe` while spending `37k–200k` predictor rollouts per episode. The mechanism is structural: CEM asks `pi(a|z)` only for step `0` sampling, fills steps `1..H-1` with uniform random actions over 17 moves, and scores candidates by predicted `V(z_H) + sum r - E_prior` without retaining `log pi(a|z)`. When `t9`'s policy was broken (`0` table placements), random-walk CEM rescued it; once the policy is competent, random-walk CEM overrides precision crafting moves.

## 4. Zendo Non-Regression Check (`2100000..2100047`, Locked Phase 1-C Exact Flags)

| Model | Arm | Solved (`/192`) | Rate | `SF` | `Conj` | `RelC` | `ParC` | Mean Steps | Paired vs `t9` (`w/l/t`, `p`) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|
| `t9` | `A3_MASKED` | `192` | `100.0%` | `48` | `48` | `48` | `48` | `10.49` | Reference (`CLUE_RANDOM`: `192/192`, `15.21` steps) |
| `t9` | `A3` (unmasked) | `136` | `70.8%` | `23` | `23` | `45` | `45` | `29.17` | Reference |
| `p1d_h5_s2026` | `A3_MASKED` / `A3` | `192` / `127` | `100.0%` / `66.1%` | `48` / `34` | `48` / `33` | `48` / `30` | `48` / `30` | `10.32` / `30.26` | Msk `0/0/48` (`p=1.00`, steps `22/25/1`, `p=0.771`); Unm `15/23/10` (`p=0.256`) |
| `p1d_h5_s2027` | `A3_MASKED` / `A3` | `185` / `99` | `96.4%` / `51.6%` | `48` / `20` | `41` / `26` | `48` / `26` | `48` / `27` | `14.21` / `36.74` | Msk **`0/7/41` (`p=1.56e-2`)**, steps `15/33/0` (`p=1.33e-2`); Unm **`5/26/17` (`p=1.92e-4`)** |
| `p1d_h5_s2028` | `A3_MASKED` / `A3` | `187` / `99` | `97.4%` / `51.6%` | `46` / `16` | `45` / `21` | `48` / `38` | `48` / `24` | `14.66` / `36.69` | Msk `0/5/43` (`p=6.25e-2`, steps `11/37/0`, `p=2.22e-4`); Unm **`8/28/12` (`p=1.19e-3`)** |
| **`H5` 3-seed mean** | **`A3_MASKED`** | **`188.00`** | `97.9%` | `47.3` | `44.7` | `48.0` | `48.0` | `13.06` | Solves **`0/9/39` (`p = 3.91e-3`)**; steps `16/32/0` (`p = 2.93e-2`) |
| **`H5` 3-seed mean** | **`A3` (unmasked)** | **`108.33`** | `56.4%` | `23.3` | `26.7` | `31.3` | `27.0` | `34.56` | Solves **`10/34/4` (`p = 3.88e-4`)** (`-27.7` eps) |
| `p1d_h20_s2026` | `A3_MASKED` / `A3` | `192` / `110` | `100.0%` / `57.3%` | `48` / `23` | `48` / `28` | `48` / `26` | `48` / `33` | `14.60` / `33.51` | Msk `0/0/48` (`p=1.00`, steps `15/31/2`, `p=2.59e-2`); Unm **`9/21/18` (`p=4.28e-2`)** |
| `p1d_h20_s2027` | `A3_MASKED` / `A3` | `190` / `143` | `99.0%` / `74.5%` | `48` / `41` | `46` / `17` | `48` / `42` | `48` / `43` | `11.67` / `24.64` | Msk `0/2/46` (`p=0.500`, steps `19/28/1`, `p=0.243`); Unm `16/14/18` (`p=0.856`) |
| `p1d_h20_s2028` | `A3_MASKED` / `A3` | `192` / `121` | `100.0%` / `63.0%` | `48` / `28` | `48` / `24` | `48` / `41` | `48` / `28` | `10.92` / `30.96` | Msk `0/0/48` (`p=1.00`, steps `18/29/1`, `p=0.144`); Unm `14/22/12` (`p=0.243`) |
| **`H20` 3-seed mean** | **`A3_MASKED`** | **`191.33`** | `99.7%` | `48.0` | `47.3` | `48.0` | `48.0` | `12.40` | Solves `0/2/46` (`p = 0.500`); steps `14/34/0` (`p = 5.52e-3`) |
| **`H20` 3-seed mean** | **`A3` (unmasked)** | **`124.67`** | `64.9%` | `30.7` | `23.0` | `36.3` | `34.7` | `29.70` | Solves `17/26/5` (`p = 0.222`) (**`-11.3` eps, outside `-8` margin**) |

`B0` and `B0_MASKED` matched `A3` and `A3_MASKED` identically on every checkpoint. Paired directly against `H5`, `H20` outperformed `H5` on both `A3_MASKED` (`8/1/39`, `p = 3.91e-2`) and unmasked `A3` (`25/12/11`, `p = 4.70e-2`).

## 5. Preregistered Exit Gate Verdict

| Family | Gate 1: Coverage `== 1.0` | Gate 2: Crafter Policy `B0 >= 194` & `>= 2/3` seeds | Gate 3: No Paired Map Defeat vs `t9 cem-5 A3` | Gate 4: Zendo Non-Regression (`masked >= 188`, `unmasked >= 128`, no `p < 0.05` loss) | Final Verdict |
|---|---|---|---|---|---|
| **`H5`** | **PASS** (`3/3`) | **PASS** (`230.00/288`, `3/3` seeds) | **PASS** (`31/13/4`, `p = 9.56e-3`) | **FAIL** (`masked 188.0`, `p = 3.91e-3`; `unmasked 108.3`, `p = 3.88e-4`) | **FAIL** |
| **`H20`** | **PASS** (`3/3`) | **PASS** (`228.00/288`, `3/3` seeds) | **PASS** (`27/14/7`, `p = 5.96e-2`) | **FAIL** (`masked 191.3`, `p = 0.50`; `unmasked 124.7 < 128`) | **FAIL** |

Both families fail Gate 4 under the pre-committed rules, so **no checkpoint is locked as the Phase 2 baseline**. (For transparency only: had Gate 4 been limited to masked Zendo, `H20` would have passed and the `D_cal` locking rule would have selected `p1d_h20_s2028` at combined `D_cal` MSE `0.3273`, which solved `192/192` masked Zendo in `10.92` steps and `222/288` `B0` / `230/288` `A3` Crafter policy alone. We do not waive Gate 4 post hoc.)

## 6. Root-Cause Diagnosis of What Failed

1. **Zendo regression and coupled epoch-length starvation (`EM-018`, observed mechanism; causal sufficiency untested).**
   - In `crates/smcts-jepa/src/neural_train.rs:93`, `steps_per_epoch = train_f.len().div_ceil(batch_size)`.
   - Fixing the Crafter teacher shortened Crafter episodes and reduced `train_transitions` from `3,083,298` (`t9`) to `2,168,910` (`-29.6%`) while `train_zendo` stayed nearly constant (`202,253` vs `200,607`).
   - Although `BalancedBatchSampler` draws `50/50` Crafter/Zendo minibatches, `10` epochs ran only `10,600` optimizer steps instead of `15,060`, giving Zendo `4,460` fewer gradient updates (`-29.6%`). This matches the Phase 1-B step-count trend: `t8` (`8` epochs = `12,048` steps) averaged `zendo_cal_norm_mse = 0.311` (`0.282–0.326`), `t9` (`10` epochs = `15,060` steps) reached `0.287`, and Phase 1-D (`10,600` steps) regressed across all six checkpoints (`0.312–0.352`). Shared-trunk gradient noise from `EM-017` (`42.6%` infeasible Crafter policy targets) may also compound this regression and cannot be separated without a controlled rerun.
   - Secondary `H5` vs `H20` difference (hypothesis, untested): Zendo runs a 1-step exact planner (`horizon = 1`). In `phase1b-data`, Zendo comprised roughly `4.1%` of `1,847,796` `H = 5` rollout windows. In `phase1d-data`, shorter Crafter episodes raised Zendo's share to `6.19%` at `H = 5` (`75,311 / 1,216,366` windows across `9,991` episodes) versus only `2.07%` at `H = 20` (`18,493 / 892,814` across `1,452` episodes). Higher multi-step Zendo rollout pressure at `H = 5` under reduced step count is a plausible mechanism for `H5` regressing further than `H20` (`p = 0.039` masked, `p = 0.047` unmasked).

2. **Second Crafter teacher bug across `next_subgoal`, curriculum `st_mod == 1`, and `path_to_craft_iron` (`EM-017`, established by exact state audit of `train.bin`).**
   - Decoding exact verifier crafting preconditions (`inventory.wood`, `stone`, `coal`, `iron`, `adj_table`, `adj_furnace`) from `obs` across all `1,966,657` Crafter rows in `train.bin` (`0` mismatches against `FLAG_FEASIBLE` across all `396,392` executed `action == teacher_action` rows) revealed **`500,261` infeasible `make_*` teacher labels out of `1,235,735` non-contrastive Crafter rows (`40.48%`; `376,995` = `30.51%` when executed)**:
     - `make_wood_pickaxe`: `138,125` infeasible vs `11,054` feasible (`92.6%`; executed `101,764` vs `8,070`)
     - `make_stone_pickaxe`: `188,260` infeasible vs `7,390` feasible (`96.2%`; executed `138,905` vs `5,470`)
     - `make_iron_pickaxe`: `130,962` infeasible vs `3,360` feasible (`97.5%`; executed `102,220` vs `2,692`)
     - `make_wood_sword`: `42,914` infeasible vs `4,141` feasible (`91.2%`; executed `34,106` vs `3,165`)
   - Because `train_rollout.rs:99` trains policy cross-entropy on every row with `teacher_action.is_some()` (including contrastive probes `step == u16::MAX`), the total count of infeasible `make_*` Crafter policy targets in `train.bin` is **`837,233` of `1,966,657` (`42.57%`)** (`500,261` non-contrastive + `336,972` contrastive). The same bug affects `d_cal.bin` (`21,259 / 71,526 = 29.72%` non-contrastive; `35,583 / 112,680 = 31.58%` total).
   - Three code paths produce these `500,261` non-contrastive infeasible rows (`218,625` = `43.7%` in regular episodes; `281,636` = `56.3%` in curriculum episodes):
     1. **`next_subgoal` omits post-table `inventory.wood < 1` recovery (`486,763` rows, `97.3%`).** `crates/smcts-harness/src/crafter_plan.rs:61-122` checks `inventory.wood < N` only while `tables_placed == 0`. Whenever an early `PlaceTable` or random crafting move leaves `wood == 0` with `tables_placed >= 1`, `next_subgoal` stays stuck in `Craft*` and emits infeasible `Make*` beside the table until `max_steps = 160`.
     2. **Curriculum stage `st_mod == 1` creates zero-wood deadlocks by construction (`75,948` rows, `15.2%`).** `crates/smcts-harness/src/harvest_rich_crafter.rs:277-278` gathers only `2` wood, places a table (`wood -> 0`), and hands off to `record_crafter_rich` with `tables_placed == 1, wood == 0` before any random action occurs.
     3. **`IronPickaxe` post-stone-pickaxe coal and furnace-adjacency leaks (`13,498` rows with `wood >= 1`, `2.7%`).** `12,413` rows have `wood/coal/iron >= 1` and `adj_table` but `!adj_furnace` because `path_to_craft_iron` (`crafter_plan.rs:226`) falls back to `path_to_interact_rotated(env, Tile::Table, MakeIronPickaxe, rot)` when a furnace was placed away from the table; `8,190` rows total have `coal == 0` because `next_subgoal` (`crafter_plan.rs:98`) stops checking `coal < 1` once `stone_pickaxe >= 1`.

3. **Remaining Crafter task ceilings (observed milestone counts in `milestones.jsonl`).**
   - **`IronPickaxe` (`111 / 288` solved across 6 seeds under policy `B0`, `38.5%`):** `72` of `177` unsolved episodes (`40.7%`) reach milestone `9` (Furnace Placed; `183/288 = 63.5%` reach the furnace), `31` reach milestone `8` (Iron Mined), and `35` reach milestone `7` (Coal Mined). Late-stage failure concentrates right after placing the furnace, matching `EM-017` (`wood`/`coal` depletion and non-adjacent table/furnace placement).
   - **`SurvivalHazard` (`143 / 288` solved across 6 seeds under policy `B0`, `49.7%`):** Unchanged from `t9` (`25/48`). Of `145` unsolved episodes, `139` (`95.9%`) crafted the wood sword (milestone `4`) and failed during `DefeatZombie` (pursuing a moving zombie outside the `5 x 5` local patch or dying to vitals/combat), while `4` reached milestone `10` (defeated a zombie bare-handed without crafting a sword).

## 7. Next Step Before Locking a Phase 2 Baseline

Do not tune on `2100000..2100047`. To close Phase 1-D cleanly on fresh seeds:

1. Fix all three `EM-017` sites and pin them with a verifier test asserting `0` infeasible `make_*` teacher labels under guided/random and curriculum harvesting:
   - add post-table `inventory.wood < 1` (and post-stone-pickaxe `coal < 1` / `iron < 1`) guards in `next_subgoal` (`crafter_plan.rs:61-122`);
   - remove the zero-wood handoff in `harvest_crafter_rich_curriculum` (`harvest_rich_crafter.rs:277-278`, `st_mod == 1`);
   - fix `path_to_craft_iron` (`crafter_plan.rs:226`) when no tile is adjacent to both table and furnace (e.g., place a table/furnace adjacently instead of emitting infeasible `MakeIronPickaxe` at the table).
2. Fix `neural_train.rs` so optimizer step budget (and Zendo gradient step count) does not shrink when Crafter episodes get shorter (`EM-018`) — for example, pass an explicit `--steps` budget (`15,060` matching `t9`) or raise epochs to `14` on `2.17M` rows so Zendo receives equal gradient updates.
3. Re-harvest and retrain on a fresh unused seed block (leaving `900..947`, `1000..1047`, `60000..1999999`, and Metamath untouched) and re-run the exact Gate 1–4 check.
