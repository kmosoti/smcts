# The "Egg" Incubation World: What Holds Up

Status: **exploratory.** Nothing here was preregistered, no `X1`-`X7` text changes, and no sealed or dev split was used. Code and raw output: [`spikes/egg-incubator`](../../spikes/egg-incubator). Runs used a 4-vCPU container and are not ledger rows.

## Verdict

The core idea is sound and worth building: many short lives, role symmetry, and only verified lessons crossing the death boundary. Three parts of the proposed design are wrong as written, and most of the donor crates are not needed yet.

1. **"Reachable" is not "winnable".** The proposed admission test lets through worlds that cannot be won once an adversary is present.
2. **Lessons are only true where they were learned.** Carrying them between worlds as permanent bans makes solvable worlds look impossible.
3. **Keeping everything you learn can make you worse.** What to keep matters more than how much is learned.

The Metamath testbed already in the repository avoids the second problem by construction: a countermodel or a proved lemma is true in every "life". It is the natural first home for this loop.

## Claims checked against sources

| Claim | Finding |
|---|---|
| Licences | Correct for `stateright`, `turmoil`, `wasmtime`, `egglog`, `varisat`, `oxidd`, `proptest`. `madsim`, listed as an alternative in an MIT-only row, is Apache-2.0. `oxiz` is Apache-2.0 only. |
| "Battle-tested" donors | Mixed. `varisat` had its last release in September 2020 and last push in November 2022. `oxiz` was first published in January 2026. The others are active. |
| `stateright` offers `always_reachable` / `leads_to` | **False in 0.31.0.** It has `always`, `sometimes`, and `eventually` only. |
| `stateright` checks liveness | **Unreliable.** Its documentation states that `eventually` misses violations that end in a cycle. Confirmed: it reports nothing for a two-state loop that never arrives. Pacing in circles is exactly the failure seen in Phase 1-B. |
| `turmoil` torn writes | Correct, through `block_size` behind the `unstable-fs` feature. |
| `proptest` shrinking outside `#[test]` | Correct, but it only shrinks values it generated. A recorded trace has to be wrapped in a strategy first. |
| `wasmtime` determinism caveats | Correct. The [official guide](https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html) also requires relaxed SIMD to be off or deterministic, and fuel rather than epochs. |
| E-graph blowup | Correct, see below. |
| Frontier filter from POET / OMNI-EPIC | Supported in spirit. [OMNI-EPIC](https://arxiv.org/abs/2405.15568) uses foundation models to judge interestingness, which a small local model cannot copy. [Sampling For Learnability](https://arxiv.org/abs/2408.15099) needs only a solve rate above 0% and below 100%, and reports that common regret estimates track success rate rather than regret. |

## Prior art

[Minimo](https://arxiv.org/abs/2407.00695) (NeurIPS 2024) already runs a conjecture-and-prove loop from bare axioms in propositional logic, arithmetic, and group theory. [STP](https://arxiv.org/abs/2502.00212) (ICML 2025) does it at scale in Lean, training the conjecturer on statements the prover can barely prove. [Later theory](https://arxiv.org/abs/2606.01861) reports that such conjecturers drift toward artificially complex, non-fundamental theorems. The loop is therefore not new. What would be new here is exact refutation of every false conjecture, typed warrants with explicit scope, and a small model on a laptop GPU.

## Measurements

### 1. Admission: reachable versus winnable

200 random worlds per row; the demon may replace a chosen move once or twice.

| Hazards | Demon faults | Pass `sometimes` (reachable) | Actually winnable |
|---|---|---|---|
| 80 | 0 | 200 | 200 |
| 80 | 1 | 200 | 191 |
| 160 | 0 | 198 | 198 |
| 160 | 1 | 200 | 135 |
| 160 | 2 | 200 | 108 |

`sometimes` asks whether a route exists *if the demon helps*. In the hardest setting 46% of admitted worlds cannot be won, and two worlds became "reachable" only because the demon could intervene. The correct test is a small AND-OR game solve. It was also 3 to 18 times faster here than the general checker.

A simple architect that hill-climbs on difficulty did **not** exploit the gap: 0 of 20 runs ended in an unwinnable world under either test. An earlier version of the planner gave 3 of 20, so treat drift by the architect as an open question. The admission counts above did not change.

### 2. What should survive a death

40 lineages of 12 solvable worlds each, scored on worlds 2 to 12. `calls` counts moves plus every probe spent on shrinking. Shown: half of the hazards shared between worlds.

| Memory | Solved | Wrongly gave up | Calls | Deaths |
|---|---|---|---|---|
| Wiped | 88.9% | 0% | 176 | 73.6 |
| Exact fatal state and move | 99.5% | 0% | 68 | 15.0 |
| Shrunk, thorough (4 probes per condition) | 98.9% | 1.1% | 78 | 3.8 |
| Shrunk, cheap (1 probe per condition) | 95.9% | 4.1% | 40 | 3.7 |
| Thorough, carried across worlds as **hard** bans | 91.4% | 8.6% | 63 | 3.0 |
| Thorough, carried across worlds as **soft** hunches | 99.5% | 0.5% | 67 | 3.1 |

- **Shrinking cuts deaths about fourfold but is not free.** Thorough shrinking costs slightly more calls than it saves here (78 vs 68), so it pays only when a death costs more than a probe. Cheap shrinking is fast, but 32% of its lessons also ban something harmless.
- **A shrunk counterexample is a hypothesis, not a proof.** Even thorough shrinking gave 11% over-broad lessons, because hazards overlap.
- **Hard bans carried between worlds go stale.** Wrongly giving up rises to 8-14% with thorough shrinking and 24-42% with cheap shrinking.
- **Soft carry pays only when the worlds share laws:** `-14.2` calls `[-18.5, -9.9]` with 75% shared, `-11.9 [-16.6, -7.2]` with 50%, `+2.5 [-1.9, +6.9]` with none.
- Calls are flattered by giving up early, so read them together with the solved column. This world was built to contain local laws, so the direction is expected; the sizes are what was measured.

### 3. Shrinking a trace is not finding the cause

Over 500 recorded deaths, `proptest` shrank 18.0 moves to 3.0 in 18 replays, and 15 lines of greedy deletion reached 2.5 in 27. Neither says *which conditions* killed the inhabitant. That took changing the fatal state one register at a time (14 more probes), which found 1.97 conditions on average where a true hazard has two. Lessons need interventions, which need a simulator that can be reset to an arbitrary state.

### 4. Donor crates versus plain Rust

| Graft | Result |
|---|---|
| `varisat` for "is this move banned?" | Same answers as a linear scan, and slower at every size tried: 2.0 µs vs 0.08 µs at 50 clauses, 3.7 vs 3.1 µs at 5,000. A solver earns its place for conflict analysis, not lookup. |
| `egglog` on one macro of `n` commuting moves | 54 tuples at `n = 4`, 6,058 at 8, 57,012 at 10, 523,262 and 11 s at 12. Step caps are mandatory. |
| Merging reordered macros as equal | All 2,702 reorderings reach the same end state, but only 52% survive the trip. Equality is only safe with its side conditions attached. |
| Dependency weight | The four crates bring in more than 150 packages. |

### 5. The loop itself, on Metamath

An architect writes random statements, truth tables refute the false ones exactly (73% of proposals), a non-neural prover attempts the rest, and kernel-checked lemmas join the library for the next of 8 generations. The exam is human theorems from the train split; no lemma may be a renamed exam statement. Exam budget is 1,024 calls.

| Library | Start 25, exam 219 (3 seeds) | Start 100, exam 208 (3 seeds) |
|---|---|---|
| No incubation | 12 | 4 |
| Incubated, keep every proof (about 105 lemmas) | 9, 13, 9 | 4, 5, 5 |
| Incubated, drop near-free proofs (about 30) | 12, 18, 12 | 4, 5, 5 |
| Incubated, keep lemmas reused at least twice (about 6) | 12, 18, 12 | 4, 6, 6 |
| Own proofs of human statements | 18 | 8 |
| All human theorems | 167 | 155 |

- **The loop runs and is sound:** every surviving proof was re-checked from its text by the kernel.
- **Keeping everything does not help and sometimes hurts:** extra lemmas widen the search. It lost exam tasks in all three runs from the smaller library.
- **Keeping about six reused lemmas never lost an exam task in six runs and gained in three.** Only one of those gains (6 wins, 0 losses, `p = 0.03`) is individually below 0.05, before correcting for the number of comparisons. This is a lead, not a result.
- **The gap to human theorems is enormous** (about 12 versus 167). Random proposing does not find the ideas that matter. This is where a learned architect would have to earn its place.

## What to take from the proposal

| Organ | Decision |
|---|---|
| Role symmetry and wiped episodic memory | Keep. Build on Metamath first. |
| Admission band | Keep, but use exact truth or a game solve, never `sometimes`. |
| Negative ratchet | Keep, with scope: proof-backed bans are permanent, observed bans are hunches. |
| Positive ratchet | Keep, with a retention rule from the first day. |
| Trace shrinker | Keep as about 20 lines of Rust; `proptest` stays a test dependency. |
| `stateright` | Development-time cross-check only. |
| `egglog`, `varisat` | Defer until a measured need: conditional equalities, or conflict analysis. |
| `wasmtime`, `turmoil`, `madsim`, `oxidd`, `oxiz` | Not needed until the system writes its own executable worlds or protocols. |
