# Phase 1-D Preregistration: Full-Size Retrain on Repaired Teacher Labels

Status: **Preregistered before any Phase 1-D harvest, training, or evaluation run.**
Code baseline: `develop@64a32a9b81c4` (after PR #50 merged `teacher_step` in `crates/smcts-harness/src/crafter_plan.rs` and furnace room-digging in `teacher_room.rs`).

## Question Under Test

All Phase 1-B and Phase 1-C models (`t9`, `t13`) trained on faulty Crafter action labels that never showed `place_table`. Small CPU models (width 256) jumped from 48 to 181–192 of 288 solves under policy alone once the teacher was fixed, but no full-size model (width 768, 3M-scale dataset) has been trained on repaired labels. Phase 1-D tests whether that gain holds at full size, measures 5-step against 20-step rollout practice on identical data, and decides whether a retrained checkpoint becomes the locked Phase 2 baseline.

## Seed Partitions (Verified Unused)

Both ranges below are absent from `docs/experiments/ledger.jsonl`, `docs/`, and `crates/`. They are disjoint from all retired splits (`0..347`, `400..447`, `500..547`, `700..747`, `800..847`, `10000..59999`, `1820000..`), untouched Phase 2 splits (`900..947`, `1000..1047`, Phase 2 harvest `60000..1999999`), and the Metamath sealed split. Both Phase 1-D ranges are permanently retired once this study finishes.

- **Harvest (`base_seed = 2000000`):**
  - `train`: `2000000..2002559` (`2,560` seeds)
  - `val`: `2002560..2002687` (`128` seeds)
  - `d_cal`: `2002688..2002943` (`256` seeds)
- **Fresh evaluation maps (`base_seed = 2100000`):**
  - `2100000..2100047` (`48` maps; all 6 Crafter tasks = `288` episodes/arm; all 4 Zendo families = `192` episodes/arm).

## Harvest Protocol

Harvest fresh binary shards without reusing `phase1b-data` or `phase1c-data`:

```bash
smcts harvest --base-seed 2000000 --train-seeds 2560 --val-seeds 128 --cal-seeds 256 \
  --max-steps 160 --curriculum-prefixes --contrastive-negatives --format bin --workers 20 \
  --out <phase1d-data>
```

Before training, verify in `manifest.json` that `copied_transitions == 0` across all splits and that `distinct_feasible_by_action` in `train` contains non-zero counts for `place_table`, `place_furnace`, and `make_iron_pickaxe`.

## Training Matrix (Recovered `t9` Command + Horizon Twins)

Exact `t9_wide768_h5_sharp_vp_s2026` flags recovered verbatim from the original Phase 1-B Round 2 runner (`/data/tmp/colab_p1b_round2.py`):

```bash
smcts train-jepa --data-dir <phase1d-data> --out <ckpt> --report <report> \
  --cuda --epochs 10 --hidden 768 --batch-size 2048 --lr 1.5e-3 \
  --cosine-lr --grad-clip 1.0 --core-mode modulated --rich-obs --action-rf \
  --film-norm --bce-feas --neg-feas-weight 1.5 --lambda-moment 1.5 \
  --denoiser-weight 0.10 --radial-tail-weight 0.05 --progress-boost 1.0 \
  --ema-decay 0.99 --lambda-value 1.5 --lambda-policy 1.5 \
  --rollout-batch 256 --rollout-horizon <H> --seed <S>
```

- **Controlled factor:** `--rollout-horizon` is the only difference between families:
  - `H5`: `--rollout-horizon 5` across training seeds `2026`, `2027`, `2028` (`p1d_h5_s2026`, `p1d_h5_s2027`, `p1d_h5_s2028`).
  - `H20`: `--rollout-horizon 20` across training seeds `2026`, `2027`, `2028` (`p1d_h20_s2026`, `p1d_h20_s2027`, `p1d_h20_s2028`).
- **Held off:** `--policy-rare-boost` (`0.0` default) and `--input-noise-mix` (`0.0` default).
- **Mandatory coverage check:** Every model's `train-report.json` must report `rollout_window_coverage == 1.0`. If any run falls below `1.0`, raise `--rollout-batch` identically for both families and retrain before evaluating.

## Evaluation Protocol (`2100000..2100047`, Max Budget `256`)

All evaluations run on the same `48` fresh maps using the locked Phase 1-C flags from `s_win_p1c_lock.json` (`sha256: b2deaf408341...`), without `--ensemble-ckpts` (bug `EM-015` remains open) and without comparing raw denoiser gauge readings across checkpoints.

- **Crafter locked flags:** `--core-mode modulated --exec-mode receding --potential-shaping --target-anchor none --value-weight 2.0 --policy-weight 0.95 --feas-log-weight 0.2 --max-budget 256 --base-seed 2100000 --seeds 48 --tasks crafter --arms B0,A3`
  - Each of the 6 new checkpoints evaluated with:
    1. `--planner policy` (with `--cem-horizon 5`, unused by policy mode)
    2. `--planner cem --cem-horizon 5`
    3. `--planner cem --cem-horizon 20`
  - Baseline `t9_wide768_h5_sharp_vp_s2026` (`sha256: 8172c0dee2b5...`) evaluated with:
    1. `--planner cem --cem-horizon 5` (locked Phase 1-C baseline)
    2. `--planner policy`
- **Zendo locked flags:** `--core-mode modulated --zendo-planner exact --potential-shaping --target-anchor none --value-weight 1.0 --policy-weight 0.5 --feas-log-weight 0.5 --max-budget 256 --base-seed 2100000 --seeds 48 --tasks zendo --arms B0,A3,B0_MASKED,A3_MASKED`
  - Run on all 6 new checkpoints and `t9` (plus `CLUE_RANDOM` once as reference).

## Statistical Test and Comparisons

Every hypothesis test is **paired by map** across the `N = 48` evaluation maps (`2100000..2100047`) using the **exact two-sided binomial sign test**.

- For a single checkpoint pair `(A, B)`, each map `m` yields integer task solve counts `S_A(m), S_B(m) in {0..6}`. Let `w` be the count of maps with `S_A(m) > S_B(m)`, `l` be the count with `S_A(m) < S_B(m)`, and `k = w + l`. The exact two-sided p-value is `p = min(1.0, 2 * sum_{i=0}^{min(w,l)} C(k, i) * 2^-k)` (`1.0` when `k == 0`).
- For a 3-seed family `F`, the family map score is `bar_S_F(m) = (1/3) * sum_{s in {2026,2027,2028}} S_{F,s}(m)`, paired against the comparator on the same 48 maps. Every individual seed's paired `w/l/t` and `p` are also reported alongside per-task solve counts.

**Preregistered comparisons:**

1. **Primary exit comparison:** Retrained pure policy alone (`B0`, `--planner policy`, zero search and zero symbolic rulebook) for `H5` and `H20` against `t9` with its locked Phase 1-C planner (`A3`, `--planner cem --cem-horizon 5`). Sensitivity checks also report `A3` policy vs `t9 A3` CEM and `B0` policy vs `t9 B0` CEM.
2. **Policy-only label-repair lift:** `H5` and `H20` (`B0`, `--planner policy`) vs `t9` (`B0`, `--planner policy`).
3. **Training horizon twin test (`H20` vs `H5`):** Paired by map under `--planner policy` (`B0`), `--planner cem --cem-horizon 5` (`A3` and `B0`), and `--planner cem --cem-horizon 20` (`A3` and `B0`).
4. **Planner value on repaired full-size models:** Within `H5` and within `H20`, `--planner cem` at horizons `5` and `20` (`A3` and `B0`) vs `--planner policy` (`B0`).
5. **Zendo non-regression:** `H5` and `H20` vs `t9` on `A3_MASKED` (solved `/192` and mean steps-to-solve, paired by map) and unmasked `A3` (solved `/192`, paired by map).

## Pass Rule and Locking Rule

A training family (`H5` or `H20`) **passes** Phase 1-D if and only if all four gates hold on `2100000..2100047`:

1. **Full rollout coverage:** All 3 seeds report `rollout_window_coverage == 1.0`.
2. **Crafter non-inferiority ("at least matches"):** The family's 3-seed mean Crafter solve count under pure policy alone (`B0`, `--planner policy`) is `>= t9_cem5_a3 - 6` episodes of `288` (non-inferiority margin `Delta = -6 / 288 = -2.08 pp`, matching the `~6`-episode 3-seed standard deviation observed in Phase 1-B and 1-C), **and** at least 2 of the 3 seeds individually achieve `>= t9_cem5_a3 - 6`.
3. **No paired map defeat:** On the 3-seed per-map mean `bar_S(m)`, `t9 A3` (`--planner cem --cem-horizon 5`) does not beat the family's pure policy (`B0`, `--planner policy`) at two-sided exact sign-test `p < 0.05`.
4. **Zendo non-regression:** The family's 3-seed mean solves `>= 188/192` on `A3_MASKED` (within `<= 4` episodes / `2.08 pp` of `192/192`), solves within `<= 8` episodes (`4.17 pp`) of `t9` on unmasked `A3`, and suffers no statistically significant paired-map defeat (`p < 0.05`, two-sided exact sign test) against `t9` on masked or unmasked Zendo.

**Model locking rule (zero tuning on evaluation maps):**

- If **neither** family passes all four gates, Phase 1-D **fails**: lock no new Phase 2 baseline, keep `t9` as reference, and diagnose the failure without tuning on `2100000..2100047`.
- If **exactly one** family passes, select that family.
- If **both** families pass, select between `H5` and `H20` by this strict order:
  1. If one family beats the other on paired-map exact sign test (`p < 0.05`, two-sided) on 3-seed mean policy-alone (`B0`, `--planner policy`) Crafter solves, select the winner.
  2. Else if one family beats the other on paired-map exact sign test (`p < 0.05`, two-sided) on matched-horizon CEM (`H20` at `--cem-horizon 20` vs `H5` at `--cem-horizon 5`, `A3`), select the winner.
  3. Else prefer `H20` if its 3-seed mean policy-alone Crafter solve count is within `<= 3` episodes of `H5` (retaining 20-step imagination stability for Phase 2 at no practical policy cost); otherwise select the higher 3-seed mean policy-alone family.
- **Seed lock within the chosen family:** Lock the single seed (`2026`, `2027`, or `2028`) with the lowest training-time sealed `D_cal` combined normalized MSE `0.5 * (crafter_cal_norm_mse + zendo_cal_norm_mse)` from `train-report.json` (ties broken by lower `crafter_cal_norm_mse`, then lower seed ID). This uses zero evaluation-map information to choose the checkpoint.
