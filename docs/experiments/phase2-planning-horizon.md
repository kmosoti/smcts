# How far should the model think ahead?

Follows the [Phase 1-C review](phase1c-review.md). Exploratory: small models (width 256) in a cloud container, on fresh maps, not ledger-grade. No sealed maps were used.

**Principle under test:** the model may plan only through what it knows. Past that edge it falls back on familiar habits, then acts, looks, and learns from what goes wrong.

## Nothing caps it at 5

Five is a setting: `--cem-horizon` when playing and `--rollout-horizon` in training. The value head already looks further. It is trained on returns discounted by 0.96 a step, which reaches about 25 moves.

## How far imagination stays true

Error of the imagined state against the real one, relative to a constant guess (1.0 = worthless). 120 fresh maps, true actions given.

| Steps ahead | `t9`, practised 5 | Small, practised 5 | Small, practised 20 |
|---|---|---|---|
| 1 | 0.12 | 0.19 | 0.21 |
| 5 | 0.27 | 0.38 | 0.38 |
| 10 | 0.39 | 0.50 | 0.45 |
| 20 | 0.51 | 0.66 | 0.52 |
| 50 | 0.71 | 1.11 | 0.66 |

- **Practice at 20 steps keeps far imagination useful** at almost no cost close up. One model of each kind was measured.
- **The unknown is where it breaks.** Five steps ahead, `t9`'s error is 0.26 if the path stayed inside the 5 x 5 view it started with, and 0.47 if it left.
- **The gauge knows, close up.** Its rank correlation with the real error is 0.96 at one step and 0.66 at five, but only 0.29 at twenty.

## Does thinking further win more games?

Not here. Three models practised at 5 steps and three at 20, all with every multi-step window used. Each played the four harder tasks on 24 fresh maps (288 episodes a cell). The comparisons were fixed before the run.

| How moves are chosen | Practised 5 | Practised 20 |
|---|---|---|
| Policy alone | 136 | 132 |
| Old planner, 5 ahead | 131 | 121 |
| Old planner, 20 ahead | 127 | 129 |
| Guided planner, 20 ahead | not run | 129 |

No planned comparison is significant (smallest p = 0.36 by map). So on these tasks the policy alone is as good as any planner tried, and in a two-map timing it was about 20 times faster than the old planner at 5 steps (0.07 s against 1.5 s).

**This corrects the Phase 1-C review**, which said the planner holds corrected models back. Those models had practised on only 10% of the multi-step windows. With full practice the gap is not significant (131 against 136, p = 0.8).

A tie does not show that planning is useless. These models are small, and the teacher's habits already cover these tasks. Planning should pay where habit fails and the model still knows the ground.

## Two planner findings

- **The old planner imagines a random walk.** It asks the policy about the first move only. Later moves start as uniform draws from 17 actions, with at most 64 tries, so a longer horizon mostly adds noise.
- **Always taking the top imagined score is worse than not planning:** 8 to 18 of 64 tuning episodes, against 29 for the policy alone. Tilting the policy's odds by what was imagined brings it level (27 to 29). Stopping paths at one gauge reading did not help (18, one run).

`--planner policy` and `--planner guided[:weight[:noise limit]]` add both options. The default is unchanged.

## The teacher and the furnace

On about one iron-pickaxe map in six, no tile beside the table had the straight run-up the furnace rule needed. The teacher now looks a few real moves ahead and digs out room. It finishes 987 of 1,000 fresh maps, up from 164 of 200.

Iron pickaxe is the hardest of the six tasks: the teacher needs 63 steps on average, against 22 for the stone pickaxe, and it is the only task that needs coal, iron and a furnace. This world has no diamonds.

## Which phase this belongs to (proposal)

| Work | Phase | Why |
|---|---|---|
| Corrected teacher, retraining at full size, 5 against 20-step practice | **1-D** | Same model, world and question. It repairs the training data behind the 1-B and 1-C models |
| Policy-only as a standing baseline arm | **1-D** | Every Phase 2 claim has to beat it |
| Remembered, verified skills | **2** (`X7`, wave 2.2) | Already preregistered there |
| Planning only on known ground, by the gauge | **2** | A new decision rule. It needs its own hypothesis |

1-D should finish first. Skills measured against a model that was never taught to place a table would look better than they are.

**Proposed 1-D exit:** on fresh maps, the retrained policy alone at least matches `t9` with its planner, and the 5 against 20-step result is recorded either way. Then lock that model as the Phase 2 baseline.

Per-game outcomes behind these tables and the label experiment are in [evidence/teacher-and-horizon.jsonl](evidence/teacher-and-horizon.jsonl): one row per model, planner and task, one digit per map.

## Next

1. Retrain at full size with corrected labels and 20-step practice.
2. Let the policy lead by default and spend planning only where it is unsure of its move while the gauge says the ground is known. Compare against the policy alone.
3. Give planning longer pieces to work with: remembered, verified skills such as "get wood and place a table", so that a 63-step task becomes about ten decisions.

Harvest, as recorded for the Phase 1-B data (new base seed so the maps are fresh), then train:

```bash
smcts harvest --base-seed 60000 --train-seeds 2560 --val-seeds 128 --cal-seeds 256 --max-steps 160 \
  --curriculum-prefixes --contrastive-negatives --format bin --workers 20 --out phase2-data
smcts train-jepa --data-dir phase2-data --out t20.ckpt.json --report t20.report.json --cuda \
  --epochs 10 --hidden 768 --rollout-horizon 20 --lambda-value 1.5 --lambda-policy 1.5 \
  --core-mode modulated --rich-obs --action-rf --film-norm --bce-feas --seed 2026
```

The ledger records `t9`'s width, epochs, horizon and value and policy weights, but not its full command. Copy the learning rate, batch size, EMA and other flags from the original script, and train a `--rollout-horizon 5` twin so the two changes can be told apart. Check that `rollout_window_coverage` is 1.0 in the report.
