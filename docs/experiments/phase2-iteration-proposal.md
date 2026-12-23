# Proposal: How to Iterate on the Phase 2 Plan

Status: **proposal, nothing adopted.** `phase2-preregistration.md` stays in force until the user signs off. Inputs: the [peer review](phase2-peer-review.md), the [Metamath testbed results](phase2-metamath-testbed.md), and the [Egg corroboration](phase2-egg-corroboration.md).

## The change in one paragraph

Phase 2 currently starts by training a predicate head to revive CEGAR on Crafter, where only 0.39% of moves are rejected. Instead, first find out what causes `A3 < B0` using switches that already exist, then move the symbolic work to a world where refutation is frequent and exact, and make "what deserves to be remembered" the central question. Three new testbeds become one.

## Evidence that forces a change

| Evidence | Consequence |
|---|---|
| Crafter `t9`: 0.39% of moves rejected; 23 of 44 lost episodes had no rejection at all | Predicate CEGAR cannot fix this gap on Crafter. Move `X1` elsewhere. |
| Metamath: guided search hits refuted states on 43-62% of moves; pruning adds +26.9 pp to weak guidance and +2.2 pp to strong guidance | Refutation has real work here, and its value shrinks as guidance improves. A learned policy may absorb it. |
| Metamath gates G2 and G3 failed with the full library | The rung needs a harder setting, fixed before the next dev run. |
| Hard bans carried across worlds: wrong surrender on 8-42% of solvable worlds | `X3` cannot persist `R-` "proofs" across maps as written. Scope them first. |
| Keeping every self-proved lemma: no gain, sometimes a loss | `X3`, `X5`, and `X7` all need a retention rule and a keep-everything control. |

## Design changes

**Warrants with scope.** Every stored lesson carries how it is known and where it holds.

| Warrant | Example | Holds | May prune? |
|---|---|---|---|
| Proved | countermodel, kernel-checked lemma | everywhere | yes |
| Observed | verifier rejected this action in this exact state | same world, same state | yes, there only |
| Generalised | shrunk or predicate-split rule | unknown | no: penalty only, deleted when contradicted |

This separates two things `cegar.rs` merges today, where one failure is labelled `Proved`.

**Incubation loop on Metamath.** One model, three seats: the *architect* proposes statements, the *falsifier* refutes them exactly by truth table, the *prover* attempts what is left. Only verified lemmas cross generations, and only through the retention rule. The architect cannot cheat with false or unprovable statements, because the logic is complete and small statements are decided outright. It can still drift into pointless complexity, so it is judged only by an exam it never sees.

## Hypotheses

| ID | Proposal | Wrong if |
|---|---|---|
| `X1` | Move to Metamath. Refutation-aware search versus the same search without it, **with a learned policy in both arms** | 95% interval lies at or below 0. An interval that merely includes 0 is inconclusive and does not pass the gate |
| `X2` | Keep, on Metamath: flip a predicate bit, check the action moves the implied way more than for random flips | no difference from random flips |
| `X3` | Split. **a:** proved warrants carried across tasks. **b:** generalised warrants carried softly across Crafter maps. Compare persist minus wipe on the same shuffled orders | **a:** no gain at equal calls. **b:** no gain, or wrong-surrender rate rises by more than 1 pp |
| `X4` | Name one primary cell in advance: 1.5M parameters with search and memory versus 20M with the policy alone, at equal wall-clock per decision | difference below a pre-stated +5 pp margin |
| `X5` | Keep, but the sleep set comes from the incubation loop | no-search solve rate does not improve on the exam |
| `X6` | Defer. Nothing measured so far depends on it | - |
| `X7` | Score every task: matched tasks for step ratio, plus a mean that charges unsolved tasks the full budget | either measure fails to improve |
| **`X8`** (new) | Incubation with retention beats the same total calls spent directly on the exam | no gain in solved exam tasks at equal total calls |
| **`X9`** (new) | A learned architect beats the random architect at equal calls | no gain, or gain only on its own statements |
| **`X10`** (new) | Siblings raised on different experience, at equal total compute: (a) one model alone, (b) siblings pooling verified solutions, (c) siblings teaching each other, paid by the student's later solo exam | (b) does not beat (a): the shared-lives idea fails. (c) does not beat (b): interaction adds nothing beyond sharing data |

`X8` charges study time. The spike did not: each run spent about 180,000 study calls, close to the exam's own ceiling of 224,000, for a gain of 0 to 6 tasks. This is a deliberately hard test. Report the break-even number of exam tasks next to the verdict.

Evidence behind `X10`, from the Phase 1-B files (288 Crafter episodes, `B0`, largest budget): checkpoints far behind `t9` (`r3`, `t1`) solve **no** episode that `t9` fails, while near-equals (`t5`, and `t8` with two seeds) solve 18, 27, and 21 that it fails. Useful partners are peers with a different history, not ancestors. The early checkpoints also ran with weaker planning settings, so this is suggestive only. The candidate world for `X10` is [Meadow](phase2-meadow-world.md), where a hand-made version of all three arms already works: contact makes different siblings useful, teachers who model the listener do best, and teaching evolves only when teachers are paid for their own students. Two conditions follow for `X10`: exams use a proper scoring rule, and every group also sits an exam with an outsider, because six of the 72 populations paid that way evolved a private code of consistent lies.

## Waves

| Wave | Work | Gate to continue | Rough scale |
|---|---|---|---|
| **2.0a** Attribute | Run the existing switches (anchor, hint, ban) under the locked receding configuration, plus the `A3`/`B0` pair in prefix mode, on dev seeds | One switch, or a named pair, accounts for most of the gap; otherwise record "unexplained" and move on | no new code |
| **2.0b** Fix the rung | Commit an amended testbed spec: lemma cap, a guided engagement gate, a fresh dev split | Best non-neural arm solves 10-70% and the guided refuted share is at least 10% | CPU only |
| **2.1** Learned policy | Train a small lemma-choice policy on train proofs; run `X1`, `X2` | Beats both `SIZE_REFUTE` and `FREQ_REFUTE` at equal calls. **If not, stop and fix this before adding memory** | first GPU use |
| **2.2** Memory | Warrant types in `smcts-core`; run `X3a`, `X3b`, `X8` with keep-all, keep-reused, and random-keep controls | `X3a` or `X8` supported | CPU mostly |
| **2.3** Incubate | Learned architect, sleep training: `X9`, `X5` | exam improves across at least 3 generations and 3 training seeds | GPU |
| **2.4** Scale | `X4` primary cell; then predicate logic, the next `set.mm` rung | - | GPU |
| **2.5** Confirm | One sealed run | every verdict recorded | - |

Wave 2.0a and 2.0b are independent and can run together.

## What to drop or postpone

- **Crafter-Deep:** its bottleneck is long chains, not refutation. Keep today's Crafter as a regression check.
- **Zendo-XL:** hold in reserve in case Metamath fails gate 2.0b.
- **Dialogue-Constraints:** postpone until its verifier contract exists.
- **Donor crates** (`wasmtime`, `egglog`, `varisat`, `stateright`, and the rest): none enter the runtime. Reconsider each when a measurement asks for it.
- **On-device rollout work:** `rollout_cem_gpu` already exists; profile before rewriting.

## Rules that apply throughout

- Fix gates and margins in a commit before the run that tests them. Name one primary contrast per wave.
- Report wrong surrender and ban precision wherever memory can block an action. Solve rate alone hides both.
- Cluster related theorems when testing. Neighbours in `set.mm` are not independent.
- Use at least 3 training seeds for any claim about a learned part.
- Charge every verifier call, including shrinking probes and study.
- The current dev split has been looked at once. Changing the rung in response means later results on it are weaker evidence, so carve a new dev split from train and leave the sealed split alone.

## Risks

- **A learned policy may make refutation redundant.** The drop from +26.9 to +2.2 pp hints at it. That would be a real finding against the thesis, and `X1` is written to show it.
- **Propositional logic may be too small a world.** Truth tables decide it, so it tests search and memory, not deep mathematics. Predicate logic removes exact refutation, and hunches take over.
- **This is close to Minimo.** Compare against its published setup before claiming novelty.
- **Nothing here tests conversation.** It tests whether memory and refutation are worth their cost.

## Decisions needed

1. Attribute the Crafter gap first (2.0a), before any new training?
2. Make Metamath the main Phase 2 world and postpone Crafter-Deep, Zendo-XL, and Dialogue-Constraints?
3. Adopt the three warrant types as a change to the `smcts-core` contract?
4. Accept `X8` as a test that charges study time, knowing it may well fail?
5. Build the learned version of Meadow for `X10`, after Wave 2.0 and alongside Metamath? A first learned player [now works there and at larger sizes](phase2-meadow-world.md).
6. Add the [Minecraft lane](phase2-minecraft-lane.md) as a showcase and transfer test, starting with its three steps that involve no learning?
