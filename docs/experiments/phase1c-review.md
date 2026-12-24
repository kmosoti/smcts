# Phase 1-C review: what holds, and why the model stalls

Reviews the [Phase 1-C findings](phase1c-findings.md) against its evidence bundle. Counts were recomputed from the raw episode records. New runs are exploratory: they ran in a small cloud container on development or fresh maps, so they are not ledger-grade. No sealed maps were run.

## The main finding: the training labels never say "place the table"

The scripted teacher plans several moves at once, for example "step left, step up, place table". The harvesters stored only the *first* move as the label for the current state. After taking it, the teacher planned again from the new tile and chose another run-up. So a plan that ends in placing a table never started with placing one.

| Teacher followed one step at a time, 200 fresh maps per task | Gather wood | Table | Wood pickaxe | Stone pickaxe | Iron pickaxe | Survival |
|---|---|---|---|---|---|---|
| Labels as harvested | 200 | 0 | 0 | 0 | 0 | 0 |
| Corrected labels | 200 | 200 | 200 | 200 | 164 | 199 |

- `T9` learned what it was shown. Its policy, sampled without the planner, never chose "place table" in 40,751 steps where that was the current goal.
- Policy alone on the 288 development episodes, sampled: 48 solved, all of them gathering wood. With the planner: 207. The planner's search and the value head have been making up for the policy.
- The same harvester code is behind Phase 1-B and 1-C data, including the rare-action and DAgger runs. Boosting rare actions cannot help where the label is missing.

`teacher_step` in `crafter_plan.rs` fixes this for all three harvesters. `tests/teacher_step.rs` follows the labels step by step and fails on the old ones.

**Gap, since fixed:** on about one iron-pickaxe map in six this teacher found no spot for the furnace and stood still. It now makes room and finishes 987 of 1,000 maps. The matched pairs below used the earlier version.

## Does fixing the labels help? Three matched pairs

Two data sets came from the same 160 training maps, one with old labels and one with corrected ones. Three pairs of small models (width 256, 15 passes, CPU) were trained on them with matching seeds, then played 288 episodes on 48 fresh maps.

| Episodes solved of 288 | Old labels | Corrected labels | Maps better / worse |
|---|---|---|---|
| Policy alone, sampled | 48, 48, 48 | **183, 181, 192** | 48 / 0, p = 7e-15 |
| With the planner | 163, 162, 158 | 168, 166, 179 | 25 / 13, p = 0.07 |

1. The label fix transforms the policy. The three corrected small models solve about as many episodes with no planning at all as `T9` solves with it (207), though on different maps.
2. For these models the policy alone beats the planner on 29 maps and loses on 10 (p = 0.003), a comparison not planned in advance. **It did not replicate:** they had practised on only 10% of the multi-step windows, and with full practice the planner and the policy tie. See [planning horizon](phase2-planning-horizon.md).
3. The policy only suggests the first move of candidate plans, and the winner is picked by predicted value alone.
4. Iron pickaxe is still unsolved: 0 to 2 of 48 in every condition.

**Limits.** The models are small and trained on little data, and the arms differ in size (175,470 old against 123,702 corrected Crafter records) because solved episodes end sooner. `T9` itself has not been retrained.

## Next

1. Harvest again with corrected labels and retrain at full size on the GPU, before any milestone-filtered DAgger. Its labels come from the same teacher.
2. Done: planners, horizons and the furnace gap are covered in [planning horizon](phase2-planning-horizon.md).

## What reproduces

Solve counts, splits, clauses, rejections and sign tests all match the raw records.

## What should be reworded

| Claim | What the records show |
|---|---|
| The rulebook now beats no rulebook | It no longer hurts. Helping is unproven: over eight development runs it won 53 episodes and lost 51. The sealed result (23 won, 7 lost) covers two models on the same 48 maps |
| The one-step ablation used modulated mode | The records say `isolated`. In that mode the rulebook loses (182 against 198, maps 3 to 19, p = 0.0009), so its value depends on the mode |
| 58–65% reach the furnace on sealed maps | `T13` with the rulebook 40%, without it 48%; `T9` 44% and 46%. About 65% is the share reaching coal |
| Criterion C3 was "mixed" | It failed on sealed maps: iron pickaxe 3/48 against a required more than 4, and masked Zendo 188/192 against a required 192 |
| The 2×2 factorial settled rare boost against DAgger | The cells differ in other ways too, including epochs, and one cell is a single seed. No variant differs significantly from `T9` |
| Splitting rules (CEGAR) helps | It now fires, but changes at most one episode per run and none on sealed maps |

The ensemble bug (`EM-015`) is real: the other members score `model_1`'s encoding instead of their own.
