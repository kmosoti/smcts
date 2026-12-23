# SMCTS Phase 2 Plan: External Peer Review

Status: **review input, not an accepted amendment.** `X1`-`X7` in `phase2-preregistration.md` are unchanged by this document. Reviewer re-runs are exploratory (retired seeds `700..747`, CPU backend) and are not ledger rows.

Reviewed: the Peer Review Brief, `docs/experiments/phase2-preregistration.md`, `docs/architecture/04-phase2-stratified-runtime.md`, the code at `develop@1b57b26` (and the PR #46 diff to `ef68f0e`), `ledger.jsonl`, and both evidence bundles (the retained `pilot.jsonl` / `report.json` / `summary.json` artifacts and the `t9` checkpoint).

Revision 2: updated after the full evidence bundle arrived. The main findings are now computed from your retained artifacts, with my own re-run as corroboration.

## 1. Verdict

**Do not start Wave 2.1 as written. Wave 2.0 (instrument first) is the right next step, but its scope and the X1/X4/X7 criteria should change first.**

The reported numbers hold up. The interpretation built on them does not, in four places that matter for the plan:

1. **The `A3 < B0` deficit is not an R-/CEGAR effect.** In your sealed-700 `t9` data the verifier rejects 0.39% of `A3` steps, and 23 of the 44 episodes `A3` loses to `B0` contain zero rejections. The deficit appears in every receding-execution run and in no prefix or open-loop run. The predicate head and predicate-split CEGAR (X1, Wave 2.1) target a failure class that is nearly absent at this operating point.
2. **CEGAR dormancy is structural, not a cell-volume problem.** Witnesses are state-only, cells that receive a positive witness are committed and never reused, and a first failure in a fresh cell is labelled `Proved`. A split is impossible by construction; making cells bigger or adding predicates does not by itself fix this.
3. **The "sign flip" is confounded with execution mode.** The legacy `r3` run was open-loop with no policy or value weights; the `t9` run was receding. Within Phase 1-B the ratchet costs 6–15 pp in all five receding runs and is within noise in all nine prefix or open-loop runs.
4. **Several falsification criteria can be passed by an inert or unchanged system.** X1 passes if the CI merely includes zero; X7 is already passed by today's `B0` under one literal reading of its metric; X4's "beats" and "without search" are undefined.

## 2. What I checked

| Item | How | Result |
|---|---|---|
| Bundle integrity | SHA-256 vs `SHA256SUMS.txt`, vs ledger EXP-018 `t9_ckpt_sha256` and the lock file | All 223 files in the evidence bundle and both files in the checkpoint bundle verify. The checkpoint hash matches the ledger and `s_win_p1b_lock.json`. |
| Claims-table rows | Recomputed from `pilot.jsonl` (budget 256) and `summary.json` | Solve counts and `max(cegar_splits)` match for the sealed-700 `t9` and legacy `r3` runs, sealed-500, dev-400 `t9`, the three `t8` seeds and `w3a`. The `A3 − B0` contrasts, intervals and win/loss counts match for sealed-700 `t9` and `r3`; my interval for dev-400 `t9` is −0.1042 at the upper end against the brief's −0.1007 (bootstrap resolution). The `infer_ms / wall_ms` ratios match. I did not recompute the EM-010 ladder row. |
| `t9` training-health row | Read `train-report.json`; recounted parameters from the weights | Every value matches; 1,549,397 parameters exactly. |
| Ten code permalinks | Read each at `1b57b26` | All point at the described code; three imprecisions (section 6). |
| Arithmetic in the brief | Recomputed means, ratios, Holm multipliers, sign-test p-values | All consistent. |
| Sealed `700..747` Crafter | Rebuilt `1b57b26`, ran the supplied checkpoint with the flags stated in the brief | See table below. Not the exact locked config (see disclosures). |
| CEGAR funnel | Same build plus stderr-only logging; verified identical records to the unmodified binary on all 48 `A3` GatherWood episodes | Section 3.2. |

Re-run (budget 256; flags as listed in the brief: receding, `H=5`, `pw=0.95`, `vw=2.0`, `fw=0.2`):

| Arm | Reported (CUDA) | My re-run (CPU reference backend) |
|---|---|---|
| `ORACLE` | 288/288, 35.5 steps | 288/288, 35.5 steps |
| `RANDOM_STEP` | 15/288 | 15/288 |
| `B0` | 195/288 `[48,48,45,31,4,19]`, 99.2 steps | 197/288 `[47,47,47,29,3,24]`, 99.8 steps |
| `A3` | 163/288, 117.6 steps | 162/288 `[46,45,40,12,0,19]`, 115.4 steps |
| `A3 − B0` | −0.1111 [−0.1632, −0.0590], w/l 7/26 | −0.1215 [−0.1667, −0.0764], w/l 5/28 |
| `max(cegar_splits)` | 0 | 0 |

**Disclosures.**
- These runs used the CPU reference inference path in this session's 4-vCPU container, not `g15-01` or a GCP Spot VM. They are reviewer checks, not ledger-grade.
- **My re-run omitted `--potential-shaping`.** The lock file shows the sealed run used `--core-mode modulated --potential-shaping` in addition to the flags the brief lists; potential shaping switches the CEM scoring branch. So my run is a near-replication under a slightly different score function. Aggregates agree within two episodes, but 42 of 288 `B0` episodes differ in outcome from yours, and I cannot say how much of that is the flag and how much is CPU-versus-CUDA numerics. Wherever possible the findings below use your artifacts; the cell-level funnel in 3.2 exists only in my instrumented run.
- Only retired seeds `700..747` were used. `800..847`, `900..947` and `1000..1047` were not touched.
- The re-run was stopped at the owner's request before finishing the six S-arms and `C1`. One arm (`S23_EXCL_HINTS`) is partial and is labelled as such where used.
- My Zendo re-run used the wrong flags and is discarded. The locked Zendo config is open-loop, `pw=0.5`, `vw=1.0`, `fw=0.5`, which the brief does not state. Your Zendo artifacts recompute correctly on their own.
- Nothing in the repository was modified, committed or pushed.

## 3. Major concerns

### 3.1 The `A3 < B0` gap is not caused by refutation machinery (affects X1, Wave 2.1, EM-013)

Evidence from your sealed-700 `t9` artifacts (`pilot.jsonl`, budget 256):

- Verifier rejections are rare: 131 in 33,988 `A3` steps (0.39%). Mean rejections per episode: `A3` 0.45, `B0` 3.19.
- `A3` loses 44 episodes that `B0` solves and wins 12. Of the 44 losses, **23 have zero rejections and zero core clauses**; 39 have at most one.
- Every one of the 44 lost episodes runs to the 192-step cap. The failure is unproductive wandering, not illegal actions or dead ends.
- The loss is concentrated in one task: StonePickaxe falls from 31/48 to 9/48, which is 22 of the 32-episode net gap. SurvivalHazard does not move (19 vs 19).
- With zero rejections there are no R- mask entries and no exclusion boxes (the conformal radius only pads exclusion boxes). In those episodes `A3` differs from `B0` only through the goal-anchor energy term, the hint boost, and core directives.

My re-run shows the same picture (144 rejections in 33,373 steps; 27 of 49 losses with zero rejections).

The deficit also tracks execution mode across your Phase 1-B runs (`A3 − B0` on Crafter, recomputed with a map-cluster bootstrap and an exact sign-flip test):

| Execution | Runs | `A3 − B0` |
|---|---|---|
| Receding | `t5` (dev), `t8` ×2 (dev), `t9` (dev), `t9` (sealed 700) | −6.3, −8.7, −9.4, −11.1, −14.9 pp; all five intervals exclude zero |
| Prefix or open-loop | `t1` ×2, `t2`, `t3`, `t4`, `t5` ×2, `t6`, `t7` (dev) | −2.4 to +1.7 pp; every interval includes zero |
| Open-loop, legacy | `r3` (sealed 700) | +8.3 pp |

The `t5` checkpoint appears on both sides: −1.7 pp in prefix mode, −9.4 pp in receding mode (with different policy weights). The ratchet's cost arrives with receding execution, not with `t9`.

Consequences for the brief's four candidate mechanisms:

- **(a) anchor:** possible, but the partial no-anchor arm does not support it as the main driver. On the 107 episodes finished before I stopped, `S23_EXCL_HINTS` solved 48, `B0` 63, `A3` 47. Removing the anchor recovered nothing. This is incomplete (107 of 288, unevenly spread over four tasks) and should be re-run.
- **(b) incomplete `CrafterStateKey`:** can only matter after a rejection, so it cannot explain the 27 zero-rejection losses.
- **(c) hint boost:** the most plausible always-on candidate. The hint key is `(subgoal, x, y, wood, tables, wood_pickaxe, stone)` and the hint is "the last action that moved me from here". Returning to a tile boosts the same move again by +0.5 probability mass, which reinforces two-tile oscillation. Under receding execution the boost is applied at every step, which fits the execution-mode pattern. This is a hypothesis from the code, not yet measured.
- **(d) `cell_blocked` self-locks:** cannot operate in `A3`/`C2` at `1b57b26`. `is_cell_blocked` requires `q_cell.depth >= cegar_d_max` (4), and with zero splits depth is always 0. My logs show `cell_blocked = true` zero times. The permalink given for (d) points at the `CrafterStateKey` mask, which is mechanism (b).

**Recommendation.** Before training `P(z, a)`, run the 2³ factorial that already exists in `neural_schedule.rs` (`S1`, `S2`, `S3`, `S12`, `S13`, `S23`, plus `B0`, `A3`) on dev seeds with the locked receding config. It needs no new code and directly attributes the gap. The bundle has single-factor S-arms only for `r3` (`w3a`: 65, 62, 63 against `B0` 62); the bottom-up S-arm protocol was never applied to `t9`. Note that the "exclusions" factor is confounded: `S2`/`S12`/`S23` switch the base config to `A3` (A3 core, `d_max = 4`, cell radius 0.10), while `S1`/`S3`/`S13` stay on `B0`. Add one arm that isolates "A3 core with exclusions off".

### 3.2 CEGAR dormancy is structural (affects mechanism 1 in the brief, PR #46, X1)

Funnel over all 288 `A3` episodes of my instrumented re-run (see the flag caveat in section 2; the code paths involved do not depend on the score function):

| Stage | Count |
|---|---|
| Planning steps | 33,373 |
| Verifier failures | 144 |
| Failures in a cell holding any positive witness | **0** (all 144 had pos = 0, neg = 1) |
| "Spurious" (`BlockedTerrain`), eligible to refine | 51 |
| Core `RequestRefine` | 51 |
| Classified `ConcreteRefutation{Proved}` | 51 |
| Splits | 0 |

Cell lookup over the same steps: 73.3% of queries fell inside an existing cell that was already committed true (so a fresh cell was allocated), 25.4% fell in no cell, 1.3% reused a free cell.

What this shows:

- **"Probes rarely collide inside one cell" is contradicted.** Three quarters of queries land in an existing cell. The `0.2^24` volume argument is not the binding constraint. The binding constraint is the reuse rule in `find_or_alloc_query_cell_with_radius`, which the brief does identify.
- **Witnesses are state-only.** `push_cell_witness` stores the current state's latent with a pass/fail label, but feasibility is a property of (state, action). A legal and an illegal action from the same state produce two witnesses at the identical point with opposite labels, which no axis-aligned split can separate and which the 15% separation rule rejects. This is the real argument for `(z, a)` predicates, and it is stronger than the volume argument.
- **One failure is labelled a proof.** `cegar.rs` L91–96 returns `ConcreteRefutation { exactness: Proved }` whenever a cell has no positive witness. A single failed action in a fresh cell bans the cell as proved. That is an unsound label today, and it contradicts the Phase 2 guardrail that learned components "never" yield an unsound proof.
- **Unit tests passed while the live path was dead**, twice (Phase 1-B hypothesis B5, then Phase 1-C oracles). X1 is the third attempt at live CEGAR.

**Recommendations.**
- Gate on live behaviour, not unit oracles: a live run must show failures arriving in cells that hold positive witnesses before any split-rate claim.
- `cegar_splits > 0` is too weak as a pass condition. PR #46 enables a unit root cell, which makes a first split trivially reachable. Require evidence that splits are useful, for example that the two children subsequently receive different verifier labels at a stated rate.
- PR #46 indexes cells on the predicted H-step end latent while labelling by the first action's verification. Feature and label are misaligned; check this before building on it.

### 3.3 `A3 == C2` is not evidence

`A3`, `C2` and `D2` map to the same `CoreConfig::a3()` and the same `cegar_d_max`; `hypotheses.md` and `report.rs` already call them aliases. "0/288 diffs" is a determinism check. The informative contrast is `C2` vs `C1`: 163 vs 162, 9 episodes differ, `C2 − C1` = +0.35 pp [−1.7, +2.4]. Turning refinement off changes almost nothing.

### 3.4 The "sign flip" is confounded with execution mode

- The two legs were run differently. `summary.json` shows the legacy `r3` sealed-700 run was open-loop with `pw = vw = fw = 0`; the `t9` run was receding with `pw = 0.95`, `vw = 2.0`, `fw = 0.2` and potential shaping.
- Within Phase 1-B, the sign of `A3 − B0` follows execution mode (table in 3.1), and the deficit is already present at `t5`.
- The positive leg is one checkpoint on one split. The same `r3` checkpoint gave −1.04 pp on dev 400 and +1.39 pp on sealed 500.
- `RANDOM_STEP` moved from 0/288 (dev 400) and 7/288 (sealed 500) to 15/288 (sealed 700) across harness versions, so the loop changed underneath the comparison.
- The Holm families differ (2 vs 12 tests), so the two `p_holm` values are not comparable.

A defensible statement is: "the ratchet costs 6–15 pp under receding execution on every checkpoint tested, and is neutral otherwise; one legacy open-loop run was positive". "Helps weak models, hurts strong ones" is not supported.

### 3.5 Statistics

- **P-value floor.** With `N_boot = 2000` the smallest p is 1/2001. Every `p_holm` of 0.0060, 0.0075, 0.0125, 0.0130 and 0.0015 in the table is that floor times the family size (12, 15, 25, 26, 3). They are censored values, not estimates. A family of 101 or more could never reach 0.05. Use at least 20,000 resamples, or an exact sign-flip test on the 48 map deltas.
- **Run-dependent Holm family.** The family is "whatever arms this invocation contained", and pooled and per-environment tests are both counted when a run has one environment. Fix the family in the preregistration by listing the tests.
- **Asymmetric correction.** `report.rs` downgrades `Supported` when `p_holm >= 0.05` but never adjusts `Falsified`.
- **Single training seed.** The map bootstrap does not capture training-seed variance. `t8`'s three seeds have SD ≈ 2.1 pp.
- **No noise floor.** Per-episode outcomes are fragile: my near-replication agrees with yours within two episodes in aggregate, yet 42 of 288 `B0` episodes flip. Run the same arm twice (CPU and CUDA, or two planner seeds) and report how many episodes flip, so that counts like "9/288 differ" can be read against it.
- **Power.** From the map-level SD of `A3 − B0` in your data and mine (0.16–0.19), the standard error at 48 maps is 2.4–2.7 pp. Minimum detectable difference at 80% power is about 7 pp unadjusted and 9–10 pp inside a 12-test Holm family. At 96 maps it is about 5 pp and 6–7 pp.

### 3.6 Provenance and ordering

- `s_win_p1b_lock.json` records `locked_at_utc` 15:27:00Z with `touched_before_lock: false`, and names the checkpoint hash, binary hash and flags. If ledger timestamps are completion times, the sealed run (EXP-018, 16:15:00Z, 2,440 s) started at about 15:34, after the lock. That ordering is consistent.
- It is self-attested, though. The lock, the dev evidence, the sealed results and ledger rows EXP-015 to EXP-018 all entered git in one commit and one HF revision, and PR #44 (with the Phase 1-B preregistration) was opened at 16:18:40Z, after the sealed run finished.
- The lock predates the ledger timestamp of the training ladder it selects from (EXP-016, 15:36:32Z). That is fine if `t9` finished earlier than the ladder as a whole, but the record does not say.

For Phase 2, push the preregistration and the lock file as their own commit before each sealed run so the order is externally checkable.

Related:
- Dev seeds `400..447` have now served Phases 1-A.2, 1-B and 1-C.
- Phase 1-B hypotheses B1–B6 have no recorded verdicts; B5 (live `cegar_splits > 0`) was falsified and should say so.
- The Phase 2 preregistration was merged about 70 minutes after the Phase 1-B sealed results and before any Phase 1-C result exists, yet X1's control and several gates depend on Phase 1-C's outcome.

### 3.7 Latency claim

- The brief says 92.7–96.3% of wall time is "synchronous host-device `infer_ms` calls" and reads this as transfer overhead. On the CPU reference path, with no device transfer at all, the same ratio is **98.7%**. The metric measures time inside neural calls, not transfer.
- An on-device rollout already exists at `1b57b26`: `rollout_cem_gpu` in `neural_runtime.rs` ("without per-step GPU->CPU syncs"), used whenever the backend is Burn and the ensemble is empty. The architecture doc lists GPU-resident rollouts as new in Phase 2.

Profile upload, kernel and readback separately before committing Wave 2.3 effort to residency. Fusing the roughly nine readbacks per rollout and batching encode with the policy call are cheaper first steps.

## 4. Architecture and design review

**What is sound.**
- Instrumenting before training (Wave 2.0) is the right order. A 40-line stderr funnel was enough to answer "why zero splits", which suggests the per-step trace will pay for itself quickly.
- "Verifier owns truth" with advisory learned heads is the right boundary, and keeping predicate bits as interned `Lit` atoms preserves the `smcts-core` contract.
- Moving from state boxes to `(z, a)` predicates addresses a real defect (section 3.2).

**Concerns.**

1. **The plan optimises safety when the observed failure is liveness.** Predicate head, failure-scoped R- and predicate CEGAR all prune illegal or refuted actions. At `t9` the feasibility head already has AUROC 0.998–0.99999 and rejections are 0.39% of steps. Losing episodes time out while wandering. Nothing in the five tiers targets loops or lack of progress except, indirectly, macros. Wave 2.0 should classify every failed episode as illegal-action, loop/dither, value error, or horizon-limited, and Wave 2.1 should be chosen from that breakdown.
2. **The soundness guardrail does not hold for generalised R- clauses.** A clause keyed on `(predicate_signature, action)` extends one verified refutation to every state with the same predicted signature. That is induction, not proof. A wrong bit then bans a legal action, which is the EM-013 failure class. Type clauses explicitly: `Proved` only for the exact verified (state, action); generalised clauses are conjectures that act as soft penalties, expire, and are retested.
3. **Ban precision is measurable for free and is not in the plan.** The verifier is cheap and deterministic. For every action masked by R-, shadow-verify it and log whether the ban was correct. Ban precision should be a primary X1 metric.
4. **Parallel search versus the determinism invariant.** Thread-timing-dependent batch composition will change floating-point results. Derive each node's RNG stream from `(seed, node path)`, fix batch order, and report an A/A noise floor (same arm run twice) next to every contrast.
5. **Persistent state becomes part of the config.** With NVMe memory, a result depends on the store's contents and the episode order. Record the store hash in the ledger and state whether sealed runs start from an empty store, a dev-populated store, or accumulate over the sealed maps.
6. **Scope.** Five tiers, seven hypotheses and three new testbeds converge on one sealed shot. The new testbeds have no baseline, so a Phase 2 failure will be hard to attribute. Consider landing one testbed (the one with the highest measured rejection rate, where X1 has something to prune) before the other two.

## 5. Hypotheses X1–X7

| ID | Problem | Suggested change |
|---|---|---|
| **X1** | Passes when the CI includes 0, so low power or an inert mechanism passes. `cegar_splits > 0` is trivially reachable with a unit root. The control (`1b57b26` state-box CEGAR) is known-dead. | Non-inferiority of `A3 − B0` with a stated margin (lower bound above −3 pp); superiority of CEGAR-on vs CEGAR-off (`C2 − C1`) on a testbed with a material rejection rate; ban precision ≥ 0.95; a split-usefulness rate. |
| **X2** | "Fails to move action probability relative to random flips" has no effect size or test. | State the minimum effect, the per-bit test, and the family of bits. See Question 2. |
| **X3** | The falsifier uses only the treatment slope; map order and difficulty drift confound it. | Test the difference in slopes (persist minus wipe) on the same randomised map orders, with several permutations. |
| **X4** | "Beats" is undefined; any-of-24 cells is a maximum-selection test; "20M without search" is undefined when `B0` already runs CEM; the size axis is confounded with tuning effort and a fixed 3.4M-transition dataset; no compute-matching rule; the thread axis is meaningless unless budget is fixed per wall-clock decision. | Name one primary cell and margin in advance; define the no-search comparator (policy argmax); equal tuning budget per size; fixed wall-clock per decision; at least three training seeds per size. |
| **X5** | Retraining noise (≈ 2 pp SD across seeds) is the size of a plausible effect; "CI includes ≤ 0" again rewards low power in the wrong direction for a pass. | At least three seeds per cycle, bootstrap over seeds and maps, and a no-new-data retrain control so that "more training" is separated from "sleep". |
| **X6** | AUROC for a 0.4%-prevalence event is dominated by negatives; "saves zero evals" is a trivially low bar. | Report precision at fixed recall and evals saved at a stated solve-rate tolerance; test where rejections are common. |
| **X7** | The metric has three readings. On your sealed-700 data today's `B0` scores 2.80× (all episodes), 2.44× (matched solved tasks) and 1.66× (solved-only mean vs ORACLE overall). Under the last reading `B0` is at 59.1 steps, already under the 71.0 bar with no macros. Solved-only means carry survivorship bias. | Use matched tasks (agent and ORACLE on the episodes both solve) plus a budget-penalised mean over all episodes; state which is primary. |

## 6. Answers to the six questions

**1. Power and the X4 grid.** 48 maps detect about 7 pp unadjusted and about 10 pp inside a Holm family. That is enough for an effect the size of the current `A3 − B0` gap, not for a 3–5 pp sleep-cycle delta. Widen to 96 maps wherever evaluation is CPU-cheap, and spend the remaining budget on training seeds rather than more maps: seed variance is invisible to the map bootstrap and is as large as the effects X5 is looking for. For X4, fewer cells with three seeds each beats 24 single-seed cells.

**2. Predicate supervision shortcuts.** Yes, the risk is real: in Crafter the violation type is largely determined by the action (`MissingTable` only arises from crafting actions), so a head can score well from the action ID alone. Force these pairs:
- same action, minimally different states that flip legality (table adjacent vs one tile away; wood 0 vs 1);
- same state, different actions, where exactly one is illegal;
- an action-only baseline head and a state-only baseline head, reporting the full head's gain over each;
- states reached by the planner, not only by the scripted teacher, since teacher traces contain few violations;
- for X2, interventions that edit the environment state so the bit's ground truth flips, in addition to flipping the bit in the latent. Check that the action distribution moves the same way under both.

**3. `R-` key granularity.** Both risks apply, and over-blocking is the worse one. If the K bits omit a relevant resource, two states with the same signature differ in legality, and a ban learned in one blocks a legal action in the other with no way to recover. Under-generalising only costs repeated verifier calls, which are cheap here. So: treat generalised bans as soft and expiring (section 4, point 2), measure ban precision by shadow verification, and when a ban is contradicted by a verified success under the same signature, treat that as the trigger for a predicate split rather than as noise. Keep the exact-state key as the only hard ban.

**4. Sleep distillation and collapse.** Use a fixed, held-out probe set of states with several verified-optimal actions, and track across cycles:
- policy entropy and the number of distinct verified solutions found per task;
- no-search solve rate on tasks that were not in the distilled traces;
- agreement with the previous cycle's policy on the probe set.
Stop a cycle if entropy or distinct-solution count falls beyond a preset fraction while solve rate is flat. Mix a fixed share of the original teacher data into every cycle and keep the cycle-0 checkpoint as a permanent comparator. Run a retrain-without-new-traces control each cycle.

**5. `Dialogue-Constraints` verifier contract.** Minimum I would require:
- constraints live in a typed, closed schema that the generator emits alongside the text, so the verifier never parses free text;
- the verifier checks the final plan against the constraint set that is active after all revisions, with revocations explicit;
- intermediate turns are scored too (a plan proposed at turn k must satisfy the constraints active at turn k), so ignoring revisions until the end does not pass;
- instances are generated with a guaranteed-satisfiable solution and a known count of solutions, and include unsatisfiable cases where the correct output is "no plan";
- baselines that game the benchmark are part of the report: latest-constraint-only, ignore-revisions, and a constraint solver given the typed schema directly. If the last one solves everything, the benchmark measures parsing, not planning.

**6. Isolate EM-013 before training `P(z, a)`?** Yes. PR #46 bundles more than the four listed changes: cell radius (0.10 → 0.25), unit root, outcome-cell indexing, removal of `cell_blocked`, the extended `CrafterStateKey`, the hint key and boost (0.5 → 0.15), `--target-anchor none`, cell-reuse rule, the `spurious` definition, and `defer_ban`. Two of the four named causes (state key, self-locks) cannot explain most of the gap (section 3.1), so a combined fix that works will be credited to the wrong change. Do it in this order:
1. the existing 2³ S-arm factorial at `1b57b26` under the locked receding config, plus the same `A3`/`B0` pair in prefix mode on the same checkpoint (no new code);
2. PR #46 with each change reverted singly;
3. only then the predicate head.

Seeds `700..747` have been spent, so further runs on them are exploratory and should be labelled that way.

## 7. Errata

- The brief gives the Crafter flags as `pw=0.95`, `vw=2.0`, `fw=0.2` and omits `--potential-shaping` and `--core-mode modulated`, which are in the lock file. It does not state the Zendo flags or that the legacy `r3` run was open-loop with zero weights.
- `neural_runtime.rs#L126` is a `return Ok(...)`; the readbacks are at L103–106 and L124.
- `cegar.rs#L103–L108` is the hysteresis-minimum check returning `Budget(0)`. The consequential path is L91–96 (`pos_count == 0` → `Proved`). A missing negative witness returns `Err`, not `ConcreteRefutation`.
- Mechanism (d)'s permalink (`neural_crafter.rs#L193`) is the `CrafterStateKey` action mask, not `cell_blocked`.
- `0.2^24` is 1.68e-17, not 1.6e-17.
- `phase1b-findings.md` reports sign-test p-values on map wins/losses; the brief reports bootstrap Holm values for the same contrasts. Both are consistent with the win/loss counts, but they are different tests.
- `SHA256SUMS.txt` lists its own hash as the SHA-256 of the empty string.
- The Wave 2.0 exit gate ("explains `A3 < B0` purely from logged traces") is not falsifiable as worded. Replace it with a per-episode cause taxonomy plus an ablation that flips a stated share of the lost episodes.
- The Wave 2.3 gate ("solve rate increases with thread count on at least one model size") has no interval or multiplicity control.
