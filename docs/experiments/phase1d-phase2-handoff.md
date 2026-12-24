# Handoff: Phase 1-D and Phase 2 findings

For whoever carries this on with GPU access. It says what was found, how sure we are, and what is open. Details and raw numbers are in the linked documents.

## Start here

**The scripted teacher never taught the model to place a table.** The harvesters labelled each state with the first move of a longer plan, and the table was never the first move. This affects all Phase 1-B and 1-C training data, so `t9` and `t13` learned from faulty lessons. The teacher is fixed. **No full-size model has been retrained yet, so the benefit at full size is unproven.** That retrain is Phase 1-D.

## How sure we are

*Established* means a direct count or a test that anyone can rerun. *Exploratory* means small models or worlds, in a 4-core cloud container. None of the new runs is a ledger row.

| Finding | Status |
|---|---|
| The old labels cannot finish any task past gathering wood | Established |
| Corrected labels transform the policy of small models | Exploratory, three of three pairs, every map that differed |
| The same holds at full size | **Not tested** |
| Imagination gets worse with distance, and on ground the model has not seen | Exploratory: `t9` and small models |
| 20-step practice improves far imagination | Exploratory, one model of each kind |
| Looking further ahead wins more games | Not supported: every planner tied |
| The planner holds the corrected model back | **Retracted** |
| Pruning refuted states helps proof search | Supported on one dev split, without a learned policy |
| Teaching can evolve in Meadow | Exploratory, hand-designed agents |

## Phase 1-D findings

Source: [Phase 1-C review](phase1c-review.md).

**The label defect.** Each column is 200 fresh maps, with the teacher followed one step at a time:

| | Gather wood | Table | Wood pickaxe | Stone pickaxe | Iron pickaxe | Survival |
|---|---|---|---|---|---|---|
| Old labels | 200 | 0 | 0 | 0 | 0 | 0 |
| First fix | 200 | 200 | 200 | 200 | 164 | 199 |

- `t9`'s policy never chose "place table" in 40,751 sampled steps where that was the goal. Its planner and value head were covering for it: 48 of 288 development episodes with the policy alone, 207 with the planner.
- Rare-action boosting and DAgger used labels from the same teacher. The milestone-filtered DAgger planned next would have too.
- The remaining iron-pickaxe failures were a furnace with nowhere to go. The teacher now digs out room and finishes 987 of 1,000 maps.

**Effect on small models.** Three matched pairs, 288 episodes each, on fresh maps. These used the first fix, before the furnace change:

| | Old labels | Corrected labels | By map |
|---|---|---|---|
| Policy alone | 48, 48, 48 | 183, 181, 192 | p = 7e-15 |
| With the planner | 163, 162, 158 | 168, 166, 179 | p = 0.07 |

**Phase 1-C claims to reword.** The counts reproduce, but:

- The rulebook no longer hurts. That it helps is unproven: it won 53 and lost 51 episodes over eight development runs.
- CEGAR now fires, but changes at most one episode in any run.
- The one-step ablation ran in `isolated` mode, not `modulated`.
- 40% to 48% of sealed iron-pickaxe episodes reach the furnace, not 58% to 65%.
- Criterion C3 failed on the sealed maps. It was not "mixed".

## Planning findings

Source: [planning horizon](phase2-planning-horizon.md).

- **Five steps is a setting, not a limit.** The value head already reaches about 25 moves.
- **Imagination breaks at the edge of the known.** Five steps ahead, `t9`'s error is 0.26 inside the view it started with and 0.47 outside it, where 1.0 is worthless.
- **The noise gauge is a good short-range signal only.** Its rank correlation with `t9`'s real error is 0.96 at one step, 0.66 at five and 0.29 at twenty. Readings from different checkpoints cannot be compared directly.
- **Practising 20 steps** cut the error 50 steps out from 1.11 to 0.66 at almost no cost close up.
- **It won no more games.** On the four harder tasks, every mix of planner and practice solved 121 to 136 of 288. The policy alone was level with the best, and about 20 times faster in a small timing.
- **Imagination should tilt the policy's odds, not replace them.** Always taking the top imagined score made the agent pace.
- **Retracted:** an earlier result said the planner held corrected models back. Those models had practised on only 10% of the multi-step windows. With full practice the gap disappears (p = 0.8).
- **Iron pickaxe is still unsolved**, at 1 to 5 of 72 in every condition.

## Phase 2 findings

**Metamath** ([testbed](phase2-metamath-testbed.md)). The kernel accepts all 48,693 `set.mm` proofs, and an independent checker accepted all 922 proofs our search found.

- Two gates fixed in advance failed: too few refutations under random play (2.6%, needed 10%) and too easy (80.4% solved, limit 70%). **The full-library version is rejected as a testbed for `X1`.**
- Pruning refuted states adds 26.9 points to weak guidance but only 2.2 to strong guidance. A learned policy may make it redundant.
- Limiting the library to 400 lemmas brings the best arm to 46% on training tasks. That rung is proposed, not approved.

**Meadow** ([shared world](phase2-meadow-world.md)). Agents meet, watch and talk.

- Watching others teaches. Honest teaching adds more, most when the teacher models what the listener lacks.
- Agents with different pasts help each other. Clones do not.
- Teaching evolved in 15 of 24 groups when teachers were paid well for *their own* students' results, and in none when paid for strangers' students or food alone. This was a follow-up: the planned gate, at lower pay, failed.
- 4 of those 15 invented a private code that misleads outsiders, so test with an outsider.
- Drawing the agent toward high noise readings lowered a lone learner's exam by 1 to 1.5 points.

**Egg** ([corroboration](phase2-egg-corroboration.md)).

- Lessons carried between worlds as hard bans go stale: the agent wrongly gave up on 8.6% of solvable worlds, against 0.5% when they were soft hunches.
- Keeping every self-proved lemma did not help, and sometimes hurt. Keeping only reused ones is a lead, not a result.

**Minecraft** is [shelved](phase2-minecraft-lane.md).

## What to know before continuing

**Finish 1-D before skills.** Skill memory is already preregistered as `X7` in Phase 2. Measured on a model that was never taught to place a table, skills would look better than they are.

**Proposed exit for 1-D:** on fresh maps, the retrained policy alone at least matches `t9` with its planner. Record the 5 against 20-step result either way, then lock that model as the Phase 2 baseline.

**Traps**

- **Harvest again.** The published `phase1b-data` and `phase1c-data` carry the old labels.
- **Seeds.** The example retrain command uses base seed `60000`, which the [preregistration](phase2-preregistration.md) reserves for Phase 2 harvests. Choose and record a 1-D range before running, and keep it apart from later Phase 2 harvests.
- **`t9`'s full command is not in the ledger.** Take the learning rate, batch size, EMA and remaining flags from the original script.
- **Check `rollout_window_coverage` is 1.0** in the training report. Low coverage caused the retracted result.
- **Change one thing at a time.** Train 5-step and 20-step twins on the same data.
- **Sealed ranges.** `800..847` is spent. `900..947`, `1000..1047` and the Metamath sealed split are untouched and should be used only as preregistered.
- **The ensemble bug `EM-015` is confirmed but not fixed.** In `neural_eval_rollout.rs` every ensemble member scores the first model's encoding.
- **The teacher still fails about 1% of iron-pickaxe and survival maps.**

## Decisions waiting for the project owner

1. Is the proposed 1-D exit accepted?
2. Does Metamath become the main Phase 2 world, and is the 400-lemma rung approved?
3. Does `smcts-core` adopt the three warrant types (proved, observed, generalised)?
4. Does `X8` charge study time, knowing it may then fail?
5. Is a learned Meadow (`X10`) built alongside?

The reasoning behind 2 to 5 is in the [iteration proposal](phase2-iteration-proposal.md), which is not adopted. The [discovery register](DISCOVERIES.md) lists what is protected by a test.
