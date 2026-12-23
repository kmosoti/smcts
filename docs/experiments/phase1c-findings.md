# Phase 1-C Adversarial Remediation, Controlled 2×2 Factorial, and Sealed `800..847` Findings

## Executive Summary

Phase 1-C audited and fixed every unresolved mechanical failure from Phase 1-B across both `smcts` (PRs #46 and #48, merged as `eb61d9e480a8`) and `FabricO11y` (`stack/follow-up-observability-hardening@0b242171`), corrected two false root-cause diagnoses from Phase 1-B (`EM-012` and `EM-013`), and confirmed the locked system **`S_WIN_P1C` (`t13_clean_rare2_s2028`)** on brand-new untouched sealed holdout maps **`800..847`** (`48` maps, `B = 256`, `EXP-2026-12-23-022`):

1. **`EM-013` root-caused, corrected, and statistically reversed (`A3 > B0` on untouched sealed `800..847`):**
   - Phase 1-B misattributed `A3 < B0` (`163` vs `195/288`) to "`A3`'s `E_prior` manifold penalty (`manifold_weight = 1.0`)". Source inspection proved `B0` and `A3` already shared identical `EnergyConfig::grounded_default()` (`manifold_weight = 2.0`).
   - Controlled autopsy (`EXP-2026-12-23-021`) proved `A3 < B0` was caused by four concrete mechanisms: (a) `eff_anchor` passing poisoned 126-dim current-patch subgoal anchors only to `A3`, (b) `verified_hints` memorizing raw `(x, y)` walking steps into 2-cycles (`9/27` `B0`-only wins occurred with `rej = 0, rmb = 0, cl = 0, sp = 0`), (c) incomplete `CrafterStateKey` omitting `coal`, `iron`, `wood_sword`, `front_tile`, and 4-neighbor `cardinal_walkable` (permanently masking `MakeIronPickaxe` and directional moves after Zombies move or Trees are mined), and (d) `cell_blocked` self-locks refusing verifier-approved legal actions.
   - Fixing all four lifted the **exact same `T9` weights** from `A3 = 162 -> 207/288` (`+15.6 pp`, beating `B0 205/288`) on dev `400..447`, and on untouched sealed `800..847` **`S_WIN_P1C A3` beat `B0` `207` vs `199/288` with ZERO map losses (`w/l/t = 7/0/41`, `p = 0.0156`, `rej = 0.49` vs `1.64`)**, while matched `T9` also flipped to `A3 > B0` (`200` vs `192/288`, `w/l/t = 13/5/30`).
2. **Live CEGAR (`C2`) mathematically unblocked on real neural rollouts (`cegar_splits = 0.0 -> 15–69`):**
   - Phase 1-B's CEGAR unit test (`phase1b_pipeline.rs`) was a synthetic self-test; live `C2` splits were mathematically unreachable (`0.0`) because `core_loop.rs:105` filtered active cells with `eval_lit(Cell).is_none()`, and `r_plus_clamping = true` committed `Lit::pos(Cell(id)) = Some(true)` on the very first verified step—orphaning every cell at `pos_count = 1` forever (`< min_pos = 2`).
   - Allowing witness-accumulating Phase 1 runners to reuse non-refuted active cells (`!= Some(false)`), indexing cells on predicted transition outcomes (`cem_res.best_cell`), partitioning witnesses across child cells after splits, and forbidding unsound bans of mixed cells unlocked live CEGAR splits on **8/8 dev models (`17–69` splits)** and on sealed `800..847` (`T13 C2`: **`15` splits**, `1` core clause vs `C1` `141` clauses = `141×` reduction; `T9 C2`: **`36` splits**, `6` clauses).
3. **`EM-012` patch-anchor diagnosis falsified:**
   - Controlled test (`EXP-2026-12-23-021`) showed `T9 H = 1 B0` with `--target-anchor none` still collapsed to `23/288` (`8.0%`, vs `H = 5` `205/288`). The real mechanism is 1-step `V(z_1)` vs `E_prior` signal-to-noise ratio when `pi(a|z)` only guides sampling and is omitted from the candidate score.
4. **2×2 Factorial (`EXP-2026-12-23-019`–`021`) resolved DAgger vs rare-action weighting (`EM-016`) and exposed ensemble rotation bug (`EM-015`):**
   - Naïve full-episode on-policy DAgger (`phase1c-data`, `5,148,506` rows on `50000..52943`) added `+1.70M` walking transitions (`move_*` share `2.03×`), diluting crafting share `1.7×` and dropping `T10` Crafter `207 -> 191/288` (`17/48` stalled at `m2`) and unmasked Zendo `139 -> 120/192`.
   - Moderate inverse-frequency weighting (`policy_rare_boost = 2.0`) on clean `3.08M` (`T13`, 3 seeds `205.7 ± 6.11` `B0`, `205.7 ± 10.41` `A3`) lifted `T13_s2028 A3` to **`214/288` (`74.3%`, `SP = 41/48 = 85.4%`, `IP = 6/48 = 12.5%`)** on dev `400..447` and **`207/288` (`71.9%`, `SP = 38/48`, `IP = 3/48`)** on sealed `800..847`, while exposing a `-2.1 pp` Zendo `Conjunctive` masked solve-rate cost (`188` vs `T9` `192/192`) from boosting `ZendoSubmitRule` alongside Crafter crafts (`8.61` vs `9.71` steps, `p = 3.31e-6` vs `CLUE_RANDOM`).
   - Testing `--ensemble-ckpts` across 3 `T13` seeds (`s2028 + s2026,s2027`) exposed **`EM-015`**: `0/144` hard Crafter solves (`95.6` rejections/ep) caused by feeding `model_1`'s `z_batch` directly into independently rotated peer predictors (`neural_eval_rollout.rs:73`).
5. **`FabricO11y` & `smcts` Spindle hardening:**
   - Fixed `ColumnarUnionDedup` `O(N_disk)` OOM on unbounded `fabric query metrics --limit 5 --json` (`fabric-query/src/columnar.rs`, bounded to `O(limit)` via heap cutoff) and non-atomic `Request::SubmitBatch` partial-commit bug (`SAVEPOINT submit_batch` in `fabric/src/spindle/{custody,server}.rs`), deployed to `~/.local/bin/{fabric,spindle}` (`fabric doctor --json` `7/7` healthy, `spindle_lag = 0`, `rss = 70 MiB < 100 MiB`).
   - Added consecutive-`full` circuit breaker (`MAX = 8`) in `smcts-harness/src/spindle.rs`, cutting `g15-01` `768`-episode Zendo runs from `>10 min` to `31–36s`.

---

## 1. Controlled Dev `400..447` Matrix (`EXP-2026-12-23-021`)

All models evaluated on `g15-01` (`RTX 3050 Ti`, `1350 MHz`) with canonical `eb61d9e4` binary (`--core-mode modulated --potential-shaping --target-anchor none`, `B = 256`):

| Model | Dataset | `rare` | `c_nmse` | `z_nmse` | Crafter `B0` | Crafter `A3` | `SP` (`A3`) | `IP` (`A3`) | `C2` Splits | Zendo Unm (`A3`) | Zendo Masked (`A3_MASKED`) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `T9` (`s2026`, cured) | Clean `3.08M` | `0.0` | `0.1672` | `0.2867` | `205 (71.2%)` | `207 (71.9%)` | `35` | `3` | `33` | `139/192 (30.2s)` | `192/192 (12.2s)` |
| `T10` (`s2026`) | DAgger `4.79M` | `0.0` | `0.1739` | `0.2740` | `191 (66.3%)` | `191 (66.3%)` | `28` | `2` | `21` | `120/192 (29.6s)` | `192/192 (12.5s)` |
| `T11` (`s2026`) | DAgger `4.79M` | `4.0` | `0.1568` | `0.2790` | `204 (70.8%)` | `198 (68.8%)` | `32` | `4` | `52` | `137/192 (24.9s)` | `180/192 (12.8s)` |
| `T11` (`s2027`) | DAgger `4.79M` | `4.0` | `0.1617` | `0.2680` | `190 (66.0%)` | `191 (66.3%)` | `34` | `1` | `29` | `117/192 (31.9s)` | `192/192 (11.1s)` |
| `T13` (`s2026`) | Clean `3.08M` | `2.0` | `0.1608` | `0.3190` | `207 (71.9%)` | `209 (72.6%)` | `39` | `4` | `19` | `130/192 (28.3s)` | `192/192 (10.3s)` |
| `T13` (`s2027`) | Clean `3.08M` | `2.0` | `0.1575` | `0.3115` | `199 (69.1%)` | `194 (67.4%)` | `33` | `1` | `35` | `124/192 (31.1s)` | `192/192 (14.0s)` |
| **`T13` (`s2028`, `S_WIN_P1C`)** | **Clean `3.08M`** | **`2.0`** | **`0.1561`** | `0.3335` | **`211 (73.3%)`** | **`214 (74.3%)`** | **`41`** | **`6`** | `17` | **`145/192 (23.3s)`** | `186/192 (8.9s)` |
| `T14` (`s2026`, `12ep`) | Clean `3.08M` | `4.0` | `0.1611` | `0.2973` | `189 (65.6%)` | `194 (67.4%)` | `31` | `2` | `69` | `134/192 (27.2s)` | `188/192 (12.9s)` |

- `T13` 3-seed summary (`s2026..s2028`): `B0 = 205.7 ± 6.11 / 288 (71.4% ± 2.12 pp)`, `A3 = 205.7 ± 10.41 / 288 (71.4%)`.
- `EM-012` isolation on `T9`: `H = 1 B0 (anchor=none) = 23/288`, `H = 1 A3 (anchor=none) = 10/288`, `H = 1 A3 (anchor=subgoal) = 7/288`.
- `EM-015` probe on 3-seed `T13` (`--ensemble-ckpts`): `0/144` on `{StonePickaxe, IronPickaxe, SurvivalHazard}` (`95.6` rejections/ep).

---

## 2. ONE-SHOT Untouched Sealed Holdout `800..847` Confirmation (`EXP-2026-12-23-022`)

Locked `S_WIN_P1C = t13_clean_rare2_s2028` (`s_win_p1c_lock.json`, `sha256 = b2deaf408341dbd0aec7716cdd4f2ff0716eb3bd9be23a2f546ff51cfd515d21`) before running a single episode on seeds `800..847`.

### Crafter (`288` episodes/arm, `B = 256`)

| Arm | Solved (`/288`) | Rate | `GW` | `WT` | `WP` | `SP` | `IP` | `SH` | `hi_ms` | `rej` | `splits` | `clauses` | Paired 48-Map Exact Sign Test |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| **`T13 A3` / `C2` (`S_WIN_P1C`)** | **`207`** | **`71.88%`** | **`48`** | **`48`** | **`46`** | **`38`** | `3` | `24` | **`9.46`** | **`0.49`** | **`15`** | **`1`** | vs `T13 B0`: **`w/l/t = 7/0/41`, `p = 0.0156`**; vs `RANDOM_STEP`/`UNTRAINED`/`B0_UNTRAINED`: `48/0`, `p = 7.11e-15` |
| `T13 C1` | `207` | `71.88%` | `48` | `48` | `46` | `38` | `3` | `24` | `9.46` | `0.49` | `0` | `141` | `141×` more clauses than `C2` |
| `T13 B0` | `199` | `69.10%` | `48` | `48` | `46` | `36` | `0` | `21` | `9.40` | `1.64` | `0` | `0` | Strictly dominated by `A3` (`+3 IP`, `+3 SH`, `+2 SP`) |
| Matched `T9 A3` / `C2` (`eb61d9e4`) | `200` | `69.44%` | `47` | `47` | `43` | `34` | **`4`** | **`25`** | `9.37` | `0.83` | **`36`** | `6` | vs `T9 B0`: `w/l/t = 13/5/30`, `p = 0.096`; `T13 A3` vs `T9 A3`: `17/11/20`, `p = 0.345` |
| Matched `T9 B0` (`eb61d9e4`) | `192` | `66.67%` | `47` | `46` | `43` | `31` | `3` | `22` | `9.19` | `2.21` | `0` | `0` | — |
| `T13 RANDOM_STEP` | `22` | `7.64%` | `13` | `9` | `0` | `0` | `0` | `0` | `1.66` | `125.35` | `0` | `0` | — |
| `T13 UNTRAINED` | `1` | `0.35%` | `1` | `0` | `0` | `0` | `0` | `0` | `0.49` | `9.12` | `948` | `579` | — |
| `T13 B0_UNTRAINED` | `0` | `0.00%` | `0` | `0` | `0` | `0` | `0` | `0` | `0.16` | `153.35` | `0` | `0` | — |
| `T13 ORACLE` | `288` | `100.00%` | `48` | `48` | `48` | `48` | `48` | `48` | `11.00` | `0.00` | `0` | `0` | Reference upper bound |

### Zendo (`192` episodes/arm, `B = 256`)

| Arm | Solved (`/192`) | Rate | `SF` | `Conj` | `RelC` | `ParC` | Mean Steps | Paired 48-Map Exact Sign Test |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| **`T9 A3_MASKED` (`eb61d9e4`, `rare=0`)** | **`192`** | **`100.00%`** | **`48`** | **`48`** | **`48`** | **`48`** | `9.71` | vs `CLUE_RANDOM` steps: `w/l/t = 37/10/1`, `p = 9.85e-5` |
| **`T13 A3_MASKED` (`S_WIN_P1C`, `rare=2`)** | `188` | `97.92%` | `48` | `44` | `48` | `48` | **`8.61`** | vs `CLUE_RANDOM` steps: **`w/l/t = 40/8/0`, `-6.03` steps, `p = 3.31e-6`**; vs `UNTRAINED_MASKED`: `12/0`, `p = 4.88e-4` |
| `T13 CLUE_RANDOM` (oracle filter) | `192` | `100.00%` | `48` | `48` | `48` | `48` | `14.64` | Strictly slower than both neural masked arms |
| `T13 UNTRAINED_MASKED` | `174` | `90.62%` | `48` | `44` | `46` | `36` | `32.27` | — |
| `T13 RANDOM_MASKED` | `126` | `65.62%` | `31` | `33` | `27` | `35` | `42.83` | — |
| `T9 A3` / `B0` (UNMASKED) | **`148`** | **`77.08%`** | `28` | `30` | `45` | `45` | `27.15` | — |
| `T13 A3` / `B0` (UNMASKED) | `145` | `75.52%` | `33` | `32` | `48` | `32` | **`23.52`** | vs `B0_UNTRAINED`: `48/0`, `p = 7.11e-15`; vs `T9` unm: `18/16/14`, `p = 0.864` |
| `T13 UNTRAINED` / `B0_UNTRAINED` | `3` / `3` | `1.56%` | `0` | `3` | `0` | `0` | `63.02` | — |
| `T13 ORACLE` | `192` | `100.00%` | `48` | `48` | `48` | `48` | `5.54` | Reference upper bound |

---

## 3. Remaining Open Bottlenecks for Phase 2

1. **`IronPickaxe` remains at `3–4/48` (`6.25–8.33%`) on sealed `800..847` despite `58–65%` reaching `m9` (Furnace Placed):** Rare-action loss reweighting alone cannot overcome `0.011%` data scarcity when combined with 192-step budget pressure and dual `Table + Furnace` adjacency; next step is **milestone-filtered DAgger** (harvesting ONLY `m7..m10` recovery prefixes, eliminating `EM-016` walking dilution) plus Crafter-only `policy_rare_boost` (leaving `ZendoSubmitRule` unweighted to keep `192/192` masked Zendo).
2. **Unaligned latent ensembles (`EM-015`):** Fix `neural_eval_rollout.rs` to run per-peer encoders and compute ensemble disagreement on gauge-invariant scalar heads (`reward`, `feas`, `value`, `policy`).
3. **`FabricO11y` NixOS fleet rollout (`EM-014`):** Upgrade `g15-01`/`do01`/`do02` NixOS `spindle` packages from `alpha.2` to match `fedora-blade`'s mutual-HMAC `fabric-server`.
