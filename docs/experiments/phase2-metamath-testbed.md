# Phase 2 Testbed: Metamath, Rung 1 (Propositional Logic)

Status: **gates fixed before implementation and before any measurement.** Results are recorded in a separate section below once run; the gates are not edited afterwards.

## Why this world

The peer review ([phase2-peer-review.md](phase2-peer-review.md)) found that on Crafter the `t9` agent is rejected on `0.39%` of steps, so `R-`, CEGAR and failure memory have almost nothing to act on. Phase 2 needs a world where a wrong choice is common and is refuted by something stronger than a heuristic.

[Metamath](https://github.com/metamath/set.mm) (`set.mm`, CC0) is a library of human-written formal mathematics checked by a very small kernel. Rung 1 uses its classical propositional calculus because that fragment is decidable: a truth table settles whether a proof state can still be completed. This is the only rung with cheap, certain refutations. On later rungs a failed search is not evidence that no proof exists, and must stay a soft hunch.

Ladder: (1) propositional logic, (2) predicate logic and set theory, (3) theorems added after a freeze, (4) shorter proofs than the library's, (5) verified Rust. Only rung 1 is in scope here.

## World contract

- **Task.** Prove a library theorem from its hypotheses using only assertions that appear earlier in the library.
- **State.** A list of open goals. Goals may contain metavariables (unknown sub-formulas).
- **Action.** Pick one earlier assertion or one hypothesis; unification fills in the details. The goal acted on is fixed by a deterministic rule. Actions that do not unify are illegal and are masked at no cost.
- **Refutation.** A state is dead if some truth assignment satisfies the theorem's hypotheses and, for that assignment, no values of the metavariables make every open goal true. The assignment is the certificate. When a formula is too large to check the verdict is `Unknown`, never `Refuted`.
- **Acceptance.** A finished search is replayed into an ordinary Metamath proof and accepted only if the kernel verifies it. The search code is not trusted.
- **Second checker.** Accepted proofs can be exported as a `.mm` file and checked by `metamath-knife`, which shares no code with ours.

## Task split

`FNV-1a(label) mod 10`: `0` sealed, `1` and `2` dev, `3..9` train. The sealed split is not evaluated by any arm in this slice, and the CLI requires an explicit flag to select it. Usage frequencies are counted on train proofs that precede the task. Labels ending in `ALT` or `OLD` (optionally followed by letters) are neither tasks nor lemmas.

## Arms (no neural network)

| Arm | Order of search | Discards refuted states |
|---|---|---|
| `RANDOM` | uniform over legal actions, restart on dead end or depth 30 | no (refutations are only logged) |
| `SIZE` | best-first, steps plus size of open goals | no |
| `SIZE_REFUTE` | same | yes |
| `FREQ` | best-first, lemma usage frequency plus size of open goals | no |
| `FREQ_REFUTE` | same | yes |

Budget is the number of proposed states sent to the verifier. Every proposal costs one, refuted or not, so the paired arms differ only in whether they act on the refutation. Weights are fixed in code and not tuned on dev.

## Gates

| Gate | Pass condition |
|---|---|
| **G1 soundness** | The kernel accepts every proof in the fixture and all of `set.mm`; rejects corrupted proofs; every proof found by search verifies; every fixture assertion is confirmed by the truth-table semantics |
| **G2 engagement** | Under `RANDOM` on dev, at least `10%` of legal actions taken from a live state lead to a refuted state |
| **G3 headroom** | The best arm at the maximum budget solves between `10%` and `70%` of dev |
| **G4 not trivial** | At most `10%` of dev is solved by any arm with a single library lemma |
| **G5 refutation value** | `FREQ_REFUTE` minus `FREQ` on dev solve rate at the maximum budget: supported if the exact McNemar test gives `p < 0.05` in favour, falsified if `p < 0.05` against, otherwise inconclusive |

If G2 fails, rung 1 does not exercise the symbolic engine and the world is rejected for `X1`, whatever the solve rate. G5 is a finding about the mechanism, not a condition for adopting the world.

## Not in this slice

No neural policy, no wiring into `smcts-core`, no change to `X1`-`X7`, and no ledger row.

## Results (dev, 316 tasks, budget 1024, one run)

The text above this heading was committed before the implementation and has not been edited. The spec did not state a number for "maximum budget"; the CLI default of `1024` was committed before the dev run and is used here. Run at commit `9fa6759` on a 4-vCPU CPU-only container (`99 s`). `probe.jsonl` SHA-256: `cdf3be7b7095f6421f09a3d0c8bc408c5be7cf035f7c98b9b370875ef61f598e`.

| Gate | Value | Verdict |
|---|---|---|
| G1 soundness | `1620/1620` fixture proofs and `48693/48693` `set.mm` proofs accepted; `0` found proofs rejected; `1609/1609` propositional assertions true under truth tables | **pass** |
| G2 engagement | `2.6%` of `RANDOM` actions from a live state were refuted (bar: `10%`) | **fail** |
| G3 headroom | best arm solves `80.4%` (bar: at most `70%`) | **fail** |
| G4 not trivial | `0.6%` solved with a single lemma | **pass** |
| G5 refutation value | `FREQ_REFUTE - FREQ = +2.2 pp`, wins/losses `7/0`, exact `p = 0.016` | **supported** |

**Decision under the rule fixed in advance: rung 1 with the full lemma library is rejected as a testbed for `X1`.**

| Arm | 16 | 64 | 256 | 1024 | Refuted share of actions from a live state | Calls wasted below a refuted state |
|---|---|---|---|---|---|---|
| `RANDOM` | 0 | 0 | 0 | 0 | `2.6%` | `38%` |
| `SIZE` | 31 | 67 | 107 | 168 | `48%` | `91%` |
| `SIZE_REFUTE` | 91 | 159 | 218 | 253 | `62%` | `0%` |
| `FREQ` | 71 | 127 | 202 | 247 | `43%` | `46%` |
| `FREQ_REFUTE` | 80 | 142 | 217 | 254 | `50%` | `0%` |

All `922` proofs found were exported and accepted by `metamath-knife` with `0` diagnostics.

### Reading

- **The rung is too shallow.** The library's own proof uses at most two lemmas for `229` of the `316` tasks. On the `24` tasks that need five or more, the best arm solves `6`.
- **Acting on refutations helps, most where guidance is weakest.** `SIZE_REFUTE - SIZE` is `+26.9 pp` (`85/0`). With frequency guidance the gain falls to `+2.2 pp`.
- **G2 was probably the wrong measurement, but it stands as failed.** Uniform random play mostly picks permissive actions that add unknowns, never solves a dev task, and leaves `39%` of its calls undecided (counted as not refuted). Excluding undecided calls gives `6.8%`, still a fail. The search arms, which resemble a real policy more closely, meet refutations on `43%` to `62%` of actions. A replacement gate based on a guided policy needs to be fixed before the next dev run, not inferred from this one.
- Neighbouring theorems are related, so the exact tests, which treat tasks as independent, overstate certainty somewhat.

### Exploratory: a difficulty dial (train only, 93 tasks, not a gate result)

`--lemma-cap N` keeps the axioms and definitions but only the first `N` theorems as lemmas. The axioms are complete for this fragment, so tasks stay provable and only get deeper.

| Lemmas available | `RANDOM` | `SIZE` | `SIZE_REFUTE` | `FREQ` | `FREQ_REFUTE` | G2 value |
|---|---|---|---|---|---|---|
| all | 3 | 43 | 75 | 73 | 75 | `2.4%` |
| 400 | 1 | 17 | 43 | 27 | 30 | `4.1%` |
| 100 | 1 | 3 | 6 | 6 | 6 | `1.8%` |
| 25 | 1 | 2 | 4 | 4 | 4 | `6.3%` |
| 0 | 1 | 2 | 3 | 2 | 3 | `8.0%` |

The dial moves the best arm from `81%` to `46%` to `6%`, so difficulty can be set where it is needed. G2 as defined fails at every setting.

### Proposed next step (needs sign-off before any further dev run)

1. Use `--lemma-cap 400` as rung 1b.
2. Replace G2 with the refuted share under `FREQ` (a guided policy that does not prune), same `10%` bar.
3. Only then add a learned policy, with `FREQ_REFUTE` and `SIZE_REFUTE` as the baselines it has to beat.
