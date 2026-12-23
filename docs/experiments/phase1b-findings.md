# Phase 1-B Empirical Findings, Gap Analysis, and `FabricO11y` Hardening

## Executive Summary

Phase 1-B moved `smcts` from `19.4%` Crafter and `88.0%` masked / `13.0%` unmasked Zendo (Phase 1-A.2 `r3_s2028`) to **`67.7%` Crafter (`195/288`, `w/l = 47/0` maps, `p = 1.42e-14`)** and **`100.0%` masked Zendo (`192/192` in `10.8` steps, `30%` faster than oracle-consistency `CLUE_RANDOM`, `p = 2.22e-4`) / `71.9%` unmasked Zendo (`138/192`, `5.5×`)** on untouched sealed holdout maps `700..747`, breaking both the `StonePickaxe` (`0/48 -> 31/48 = 64.6%`) and `IronPickaxe` (`0/48 -> 4/48 = 8.3%`) ceilings with zero oracle fallbacks.

What physically changed in the machine:

1. **Observation & data bottlenecks removed (`EXP-2026-12-23-015`):** Replaced lossy 49D scalar tile encoding (`tile / 13.0`) with unaliased 200D observations (3×3 tile one-hots, explicit table/furnace/coal/water vectors, vitals, task one-hot; Zendo negative-koan distributions and 6 exact color-parity contrasts). Farmed `3,438,102` Q12 binary (`SMCTSBN1`) transitions (`11.3×` Phase 1-A.2) on disjoint seeds `40000..42943` on GCP Spot `c3-highcpu-22` (`$0.138` total, `0` orphans), eliminating the `2.5×` horizontal BFS bias (`0.99×`) and Zendo episode dedup corruption (`10,210` `SubmitRule` rows, `349` feasible `MakeIronPickaxe` rows).
2. **Dynamics, manifold, and VRAM stability cured (`EXP-2026-12-23-016`):** Separated action-conditioned feasibility/reward/progress (`head_rf_action(z_curr, a, z_next)`), RMS-normalized bounded FiLM (`film_norm`), per-domain moment-matching (`lambda_moment = 1.5`) + empirical `mu_prior`, EMA target encoder, Value Critic `V(z)`, and Policy Prior `pi(a|z)`. Fixed a Burn `Autodiff` evaluation VRAM leak (`EM-011`) via `.freeze()`, cutting Colab T4 peak VRAM from `> 15.3 GiB` OOM to `283 MiB`. All 5 `H = 5` models trained across `1,847,796/1,847,796` rollout windows (`100%` coverage) with `0` `EM-010` explosions (`norm = 7.98–8.02`, `blocked_move_auroc = 0.9999–1.0000`).
3. **Receding-horizon lookahead + policy/value planning unlocked deep tech trees (`EXP-2026-12-23-017`):** Multi-step `H = 5` receding-horizon CEM (`exec = receding`, `pw = 0.95`, `vw = 2.0`, `fw = 0.2`) overcame 126-dim patch anchoring (`EM-012`), executing only the policy-and-value-verified step `a0` while discarding noisy tail actions `a1..a4`. On Zendo, exact `<= 91`-move 1-step enumeration replaced stochastic CEM.
4. **`FabricO11y` live telemetry hardened (`93b23b8b`):** Fixed 3-way binary skew, idle `spindle` 500 Hz spin (`98.7% -> 0.27%` idle CPU), added ZSTD Parquet compaction (`3,238 -> 67` segments, `1.12 MB -> 103 KB` manifest), pooled `SubmitBatch` UDS, `spindle_lag` + bounded 6h lookback in `fabric doctor` (`65s -> < 1s`), and glibc arena tuning (`MALLOC_ARENA_MAX=2`) dropping `fabric-daemon` RSS from `115 MiB -> 17–28 MiB` (`7/7` healthy, `spindle_lag = 0`, live `smcts` ingestion verified end-to-end).

---

## 1. Controlled Training & Dev `400..447` Technique Ladder

All 13 checkpoints trained on Colab `Tesla T4` (`5.97 CU` spent, `3,853.83 CU` remaining, `0` active sessions) and evaluated on `g15-01` (`RTX 3050 Ti`, `1350 MHz`) on dev maps `400..447` (`48` seeds × `6` Crafter / `4` Zendo tasks, `B = 256`):

| Model / Variant | Key Factor | `c_nmse` | `z_nmse` | `blk_auc` | `zsub_auc` | Crafter `B0` (`/288`) | Zendo `B0` unm. (`/192`) | Zendo `A3_MASKED` (`/192`, steps) |
|---|---|---:|---:|---:|---:|---:|---:|---|
| Legacy `r3_s2028` (`open-loop`) | Phase 1-A.2 baseline | `0.211` | `0.515` | `~0.61–0.79` | — | `69 (24.0%)` | `22 (11.5%)` | `167 (87.0%, 36.4)` |
| Legacy `r3_s2028` (`prefix`) | `A0` pure planner | `0.211` | `0.515` | `~0.61–0.79` | — | `99 (34.4%)` | `4 (2.1%)*` | `167 (87.0%, 37.3)` |
| `T1` (`h1_rich`, `prefix`, `fw=0`) | `B1` rich200 + `3.08M` + action-RF | `0.1020` | `0.1819` | `1.0000` | `0.9961` | `74 (25.7%)` (`A3=79`) | `84 (43.8%)` | **`192 (100.0%, 6.7)`** |
| `T2` (`h5_ema`, `prefix`) | `B3` `+ H=5 + EMA` (`EM-010` cure) | **`0.0927`** | **`0.1803`** | `1.0000` | `0.9923` | `88 (30.6%)` | `72 (37.5%)` | `189 (98.4%, 8.9)` |
| `T3` (`val`, `prefix`) | `B4a` `+ Value Critic V(z)` | `0.2539` | `0.4036` | `1.0000` | `0.9921` | `62 (21.5%)` | `129 (67.2%)` | `192 (100.0%, 8.1)` |
| `T4` (`val_pol`, `prefix`) | `B4b` `+ Policy Prior pi(a\|z)` | `0.1636` | `0.3753` | `1.0000` | `0.9858` | `107 (37.2%)` | `127 (66.1%)` (`A3=135`) | `192 (100.0%, 8.5)` |
| `T6` (`scale_300k`, `prefix`) | `B6` `304k` vs `3.08M` (`T4`) | `0.4431` | `0.4113` | `0.9999` | `0.9281` | `96 (33.3%)` | `61 (31.8%)` | `178 (92.7%, 25.3)` |
| `T5` (`h5_val_pol`, `prefix`) | `B3+B4` `H=5 + V + pi` (`512`) | `0.1435` | `0.3543` | `1.0000` | `0.9865` | `119 (41.3%, SP=2)` | `126 (65.6%)` | `183 (95.3%, 10.9)` |
| `T7` (`wide768`, `prefix`) | `B6` `768` vs `512` (`T4`) | `0.1649` | `0.2982` | `1.0000` | `0.9908` | `115 (39.9%, SP=3)` | `124 (64.6%)` (`A3=134`) | `189 (98.4%, 8.8)` |
| `T5` (`H=1` receding) | `EM-012` patch-anchor test | `0.1435` | `0.3543` | `1.0000` | `0.9865` | `12 (4.2%)` | — | — |
| `T5` (`H=3` receding, `fw=0.2`) | Receding lookahead | `0.1435` | `0.3543` | `1.0000` | `0.9865` | `178 (61.8%, SP=18)` | — | — |
| `T5` (`H=5` receding, `fw=0.0`) | Deeper receding lookahead | `0.1435` | `0.3543` | `1.0000` | `0.9865` | `183 (63.5%, SH=28)` | — | — |
| `T8` (`768+H=5`, 3 seeds `s2026..28`) | Combined capacity + `H=5` receding | `0.1398–0.1456` | `0.2818–0.3256` | `1.0000` | `0.9922–0.9947` | **`198.0 ± 6.08 (68.8%)`** (`191, 202, 201`) | `120–136` | `186–191 (10.0–11.1)` |
| **`T9` (`768+H=5`, sharp `V/pi=1.5`, `10ep`)** | **Locked `S_WIN_P1B`** | `0.1672` | `0.2867` | `1.0000` | `0.9898` | **`205 (71.2%, SP=34, IP=3)`** | **`139 (72.4%)`** | **`192 (100.0%, 12.4)`** |

*\*Legacy `r3_s2028` exact unmasked Zendo dropped from `22 -> 4/192` because `||E[z]|| = 3.10` centroid shift biased deterministic `argmin` into infinite `TestKoan` loops until Phase 1-B centered `z_mu = 0.25–0.40` and subtracted empirical `mu_prior`.*

---

## 2. ONE-SHOT Sealed Holdout `700..747` Confirmation (`EXP-2026-12-23-018`)

Locked `S_WIN_P1B = t9_wide768_h5_sharp_vp_s2026` (`s_win_p1b_lock.json`, `sha256 = a54ef7b2…`) BEFORE touching maps `700..747` (`48` brand-new seeds, `B = 256`).

### Crafter (`288` episodes/arm)

| Arm | Solved (`/288`) | Rate | `GW` | `WT` | `WP` | `SP` | `IP` | `SH` | Mean `hi_ms` | Mean `rej` | Paired 48-Map Test |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| **`T9 B0` (`S_WIN_P1B`)** | **`195`** | **`67.7%`** | **`48`** | **`48`** | **`45`** | **`31`** | **`4`** | **`19`** | **`9.12`** | `3.2` | vs legacy `B0`: `w/l = 47/0`, `p = 1.42e-14` |
| `T9 A3` / `C2` | `163` | `56.6%` | `48` | `45` | `41` | `9` | `1` | `19` | `8.43` | `0.5` | vs legacy `A3`: `w/l = 42/1`, `p = 1.00e-11` |
| `T9 C1` | `162` | `56.2%` | `48` | `45` | `40` | `8` | `1` | `20` | `8.44` | `0.5` | `cegar_splits = 0.00` |
| Legacy `r3_s2028` `A3` | `80` | `27.8%` | `36` | `38` | `6` | `0` | `0` | `0` | `4.87` | `45.2` | vs legacy `B0`: `+8.3 pp`, `w/l = 24/6`, `p = 1.43e-3` |
| Legacy `r3_s2028` `B0` | `56` | `19.4%` | `30` | `25` | `1` | `0` | `0` | `0` | `3.75` | `56.4` | — |
| `T9 RANDOM_STEP` | `15` | `5.2%` | `8` | `7` | `0` | `0` | `0` | `0` | `1.30` | `127.2` | `T9 B0` vs `RANDOM_STEP`: `w/l = 47/0`, `p = 1.42e-14` |
| `T9 UNTRAINED` | `2` | `0.7%` | `2` | `0` | `0` | `0` | `0` | `0` | `0.44` | `7.2` | — |
| `T9 B0_UNTRAINED` | `0` | `0.0%` | `0` | `0` | `0` | `0` | `0` | `0` | `0.11` | `149.0` | `T9 B0` vs `B0_UNTRAINED`: `w/l = 48/0`, `p = 7.11e-15` |
| `T9 ORACLE` | `288` | `100.0%` | `48` | `48` | `48` | `48` | `48` | `48` | `11.00` | `0.0` | Reference upper bound |

### Zendo (`192` episodes/arm)

| Arm | Solved (`/192`) | Rate | `SF` | `Conj` | `RelC` | `ParC` | Mean Steps | Paired 48-Map Test |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| **`T9 A3_MASKED`** | **`192`** | **`100.0%`** | **`48`** | **`48`** | **`48`** | **`48`** | **`10.8`** | vs `CLUE_RANDOM`: **`-4.70` steps (`37/11`, `p = 2.22e-4`)**; vs legacy `A3_MASKED`: `+12.0 pp` (`19/0`, `p = 3.82e-6`) & **`-25.28` steps (`48/0`, `p = 7.11e-15`)** |
| `T9 B0_MASKED` | `192` | `100.0%` | `48` | `48` | `48` | `48` | `11.4` | — |
| `T9 CLUE_RANDOM` (oracle filter) | `192` | `100.0%` | `48` | `48` | `48` | `48` | `15.5` | Neural `RefutedOnly` strictly faster |
| Legacy `r3_s2028` `B0_MASKED` / `A3_MASKED` | `173` / `169` | `90.1%` / `88.0%` | `45`/`43` | `43`/`44` | `45`/`42` | `40`/`40` | `36.0` / `36.1` | — |
| `T9 UNTRAINED_MASKED` | `159` | `82.8%` | `48` | `29` | `42` | `40` | `36.7` | `T9 A3_MASKED`: `+17.2 pp` (`p = 5.96e-8`), `-25.84` steps |
| `T9 RANDOM_MASKED` | `131` | `68.2%` | `32` | `31` | `35` | `33` | `44.2` | `T9 A3_MASKED`: `+31.8 pp` (`p = 1.82e-12`) |
| **`T9 B0` / `A3` (UNMASKED)** | **`138` / `136`** | **`71.9%` / `70.8%`** | `22`/`28` | `24`/`19` | **`47`/`44`** | **`45`/`45`** | `30.5` / `28.8` | vs legacy `B0` (`25/192`): **`+58.9 pp` (`46/1`, `p = 6.82e-13`)** |
| Legacy `r3_s2028` `B0` / `A3` (UNMASKED) | `25` / `27` | `13.0%` / `14.1%` | `1`/`1` | `10`/`13` | `7`/`5` | `7`/`8` | `57.6` / `58.0` | — |
| `T9 B0_UNTRAINED` / `UNTRAINED` | `1` / `3` | `0.5%` / `1.6%` | `0`/`2` | `1`/`1` | `0`/`0` | `0`/`0` | `63.7` / `63.0` | — |

---

## 3. Root-Caused Remaining Gaps (Answers, Not Guesses)

1. **Why `IronPickaxe` is `4/48` (`8.3%`) despite `Furnace Placed (m9)` on `~40%` of episodes:** `MakeIronPickaxe` accounts for only `349` of `3,083,298` training rows (`0.011%`) and requires simultaneous adjacency to both `Table` and `Furnace` with `iron >= 1, coal >= 1, wood >= 1` within `rung_cap = 192` steps. Closing the gap requires inverse-frequency / focal policy weighting on rare crafting actions (`MakeStonePickaxe`, `PlaceFurnace`, `MakeIronPickaxe`) plus online DAgger / self-play rollouts seeded from `m5..m9` states.
2. **Why `B0` beat `A3` on `T9` Crafter (`195` vs `163/288`, `p = 1.32e-3`) while `A3` beat `B0` on legacy `r3` (`80` vs `56/288`, `p = 1.43e-3`) (`EM-013`):** Autopsy of the `42` dev episodes where `B0` solved and `A3` failed showed `25/42` had `core_clauses > 0` (banning the entire state cell `q_cell` rather than `(q_cell, failed_action)`) and `17/42` had `core_clauses == 0`, caused strictly by `A3`'s `E_prior` manifold penalty (`manifold_weight = 1.0`) pulling `z_end` back toward the early-game centroid `mu_prior` and penalizing rare late-tech states (`StonePickaxe` / `IronPickaxe`).
3. **Why `C2` `cegar_splits == 0.0` in live runs:** Even with deferred cell banning verified in unit tests (`phase1b_pipeline.rs`), a `0.10`-radius hypercube in `R^24` has volume `0.2^24 = 1.6e-17`, so distinct feasible and infeasible Crafter states rarely land in the same `0.10` cell. Starting `C2` from coarser cells (or action-conditioned low-D projections) is required for live CEGAR refinement.
4. **Why `g15-01` `spindle` hit `admission full` after `63,518` `smcts` events (`EM-014`):** `g15-01` runs a NixOS-managed `0.1.0-alpha.2` `spindle` binary whose forwarding handshake predates `fedora-blade`'s upgraded `fabric-server` authenticated handshake (`closed; outcome unknown`), stalling remote draining at `canonical_through = 1` until `33.5 MiB` soft quota triggered `admission full`. `fedora-blade`'s upgraded stack (`spindle -> fabric-server -> fabric-daemon`) verified `0` lag (`163,632 / 163,632`) and `7/7` healthy `fabric doctor`.
5. **Implications for general conversational SMCTS:** Phase 1-B proves that coupling a compact SIGReg-regularized world model (`1.55M` params) with a learned Value Critic, Policy Prior, receding lookahead, and minimal exact symbolic refutation masks (`RefutedOnly`) outperforms both flat neural policies and oracle-filtered random search without brute-force autoregressive rollout length. The next step (`Phase 2`) replaces fixed state-cell bans with action-conditioned `(state, tool/claim)` refutation clauses and lifts `E_prior` to goal-conditioned latent priors before introducing discrete semantic/dialogue actions.
