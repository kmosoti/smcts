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
