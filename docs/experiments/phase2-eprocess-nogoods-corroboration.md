# Versioned E-Process Nogoods Proposal: What Holds Up

Status: **exploratory.** Literature, math, and source audit only. No `X1`-`X7` preregistration edits, no ledger rows, and no dev or sealed runs were executed here.

## Verdict

The research proposal identifies a real flaw in `smcts`'s current `Exactness::Proved` stamping and proposes a useful compounding-memory protocol, but its core novelty claim and online e-process certification loop do not survive scrutiny as written.

1. **Per-atom Bernoulli e-process certification is too sample-hungry for the proposed `S0` gridworld.** Certifying a single atom takes `189` to `1,284` zero-violation real transitions, while `S0` retrains every `50` transitions.
2. **Version-indexed budget spending (`2^{-v_a}`) is either redundant or broken.** Under fixed abstract cells, real-world violation rates do not change when the model retrains. Under moving encoder cells (`S3`/`S4`), retraining creates new atoms and exhausts prior weights `w_a`.
3. **Novelty is thinner than the stated 55-65%.** `arXiv:2609.32267` (*Portfolio Vigilance*) already applies anytime-valid betting e-processes across model updates under evaluator drift, alongside the December 2026 nogood cluster (`Folio`, `NoGo`, `Stencil`, `SemCDCL`).
4. **Two structural ideas survive and fit Phase 2 directly:** splitting `R-_core` into append-only exact facts vs. retractable conjectures, and adopting the 4-part compounding bar plus support-weighted shadow auditing of pruned actions.

## 1. Citation Audit (`[confirmed by probe]`)

### Verified real and on-topic

- `arXiv:2612.10848` — *Folio: Retractable Nogoods and Shared Lemmas for Multi-Branch LLM Reasoning*
- `arXiv:2612.10089` — *Learning from Failed Branches for Conflict-Driven Test-Time Reasoning* (`NoGo`)
- `arXiv:2612.10620` — *Make Each Mistake Only Once: Certified Lifting of Reasoning Nogoods across Problems* (`Stencil`)
- `arXiv:2612.05374` — *SemCDCL: Conflict-Driven Semantic Backjumping for Efficient Language Model Reasoning*
- `arXiv:2612.36767` — *Certified Directional Re-Screening for Real-Time Planning With Learned World Models*
- `arXiv:2612.10884` — *DejaVuBench: Do Agents Learn from Experience over Ultra-Long Horizons?*
- `arXiv:2612.38570` — *Memory as Program: Should Agents Run Their Experience Instead of Rereading It?* (`MemAP`)
- `arXiv:2607.14180` — *RENEW: Towards Learning World Models and Repairing Model Exploitation from Preferences*
- `arXiv:2605.15960` — *Imperfect World Models are Exploitable*
- `arXiv:2602.03974` — *Active Epistemic Control for Query-Efficient Verified Planning*
- `arXiv:2607.01531` — *OPINE-World: Programmatic World Modeling with Ontology-error-Prioritized Interactive Exploration for ARC-AGI-3*
- `arXiv:2603.02196` — *Conformal Policy Control* (Prinster et al., ICML 2026)
- `arXiv:2408.07066` — *Conformal prediction after efficiency-oriented model selection* (Liang, Zhu & Foygel Barber)
- `arXiv:2603.13156` — *When Your Model Stops Working: Anytime-Valid Calibration Monitoring*
- `arXiv:2602.20829` — *Rethinking Clause Management for CDCL SAT Solvers*
- `arXiv:2604.21688` — *A-IC3: Learning-Guided Adaptive Inductive Generalization for Hardware Model Checking*

### Wrong, mismatched, or unresolved

| Cited ID | Claimed topic in proposal | Actual result |
|---|---|---|
| `arXiv:2602.06219` | "Coupled Local and Global World Models" (exploit-patching) | **Wrong.** Actual paper is *Classical Reversible Computation by Quantum Coherence* (semiconductor spin qubits). |
| `arXiv:2608.23064` | Bernoulli e-process derivation | **Mismatched.** Actual paper is *Sequentially valid inference for probabilistic inflation forecasts*. |
| `arXiv:2611.32032`, `arXiv:2610.23746` | ATMS / Ville's inequality citations | `[inferred / unverified]` — did not resolve in web search. |

### Underplayed novelty threat

- `arXiv:2609.32267` (*When Can Old Evaluations Certify a New Model? Label-Efficient Release Decisions under Evaluator Drift*, **Portfolio Vigilance**) mixes historical-advice and trusted-label betting experts using anytime-valid test martingales to certify new model versions under drift. The proposal noted this paper as unread. Together with `Folio`, `NoGo`, and `Stencil`, it leaves a narrower novelty window than 55-65%.

## 2. Mathematical Checks (`[confirmed by calculation]`)

### Sample-complexity wall in `S0`

For the proposed e-process `E_t = Π (1 − λ(X_i − ε_a))` with budget `δ_{a,v} = δ · w_a · 2^{-v_a}`, even at the sharpest valid boundary `λ → 1 / (1 − ε_a)` (where a single violation zeros `E_t`), certifying one atom with zero violations requires `n ≥ ln(1 / δ_{a,v}) / (−ln(1 − ε_a))` fresh transitions from `ρ_c`:

| Atom count (`w_a = 1 / N`) | `δ`, `v_a` | Threshold `1 / δ_{a,v}` | `ε_a` | Min clean transitions per atom |
|---|---:|---:|---:|---:|
| `400` (`100` cells × `4` actions) | `0.05`, `1` | `16,000` | `0.01` | **`964`** |
| `400` (`100` cells × `4` actions) | `0.05`, `1` | `16,000` | `0.05` | **`189`** |
| `10,000` | `0.05`, `1` | `400,000` | `0.01` | **`1,284`** |

At `ε_a = 0.05`, a single 4-atom clause with `κ = 2` already carries an unsound-prune bound of `0.05 + 2 · 4 · 0.05 = 0.45` (`45%`). The proposed `S0` benchmark runs `200` training tasks across `10^5` states and retrains every `50` real transitions. Almost no atom can gather `189` to `1,284` clean i.i.d. samples from `ρ_c`, so the e-process arm either certifies almost nothing (tripping its own kill criterion `K2`) or relaxes `ε_a` until Claim 2 is vacuous.

### The `2^{-v_a}` version-budget dilemma

- **Fixed cells (`S0`-`S2`):** `p(a^v)` is defined against the *real* environment distribution `ρ_c`, which does not change when the learned model retrains. For a finite effect alphabet `E`, indexing atoms by `(c, u, e)` survives arbitrary retrains with zero `2^{-v_a}` decay; `2^{-v_a}` is only lazy allocation when `|E|` is unbounded.
- **Moving encoder cells (`S3` JEPA / `S4` LLM):** Encoder updates shift cell boundaries and create new atoms rather than new versions of old atoms. As the proposal acknowledges, `w_a` allocation breaks and the budget can run out.

### Claim 2 scope gap

Claim 2 bounds `P(C prunes a real solution) ≤ δ + κ · Σ_{a ∈ S(C)} ε_a` for **one fixed clause `C`**. During search, many stored clauses fire along a held-out solution path. The probability that *any* clause in the store prunes the path sums `κ · ε_a` over all distinct support atoms of all firing clauses along that path. Capping single-clause support `|S(C)| ≤ k_max` does not bound the store-wide union.

## 3. Alignment With `smcts` Source (`[verified in source]`)

- **Misread by the proposal:** `smcts` does not mint refutations directly from world-model predictions. Refutations come from the deterministic verifier in [`crates/smcts-harness/src/refute_loop.rs`](../../crates/smcts-harness/src/refute_loop.rs) (`L148-L201`).
- **Real soundness bug confirmed in `smcts`:** [`crates/smcts-bridge/src/cegar.rs`](../../crates/smcts-bridge/src/cegar.rs) (`L94`) returns `Exactness::Proved` for an entire abstract hypercell after a single failure when `pos_count == 0`. [`crates/smcts-core/src/machine.rs`](../../crates/smcts-core/src/machine.rs) (`L19`) and [`crates/smcts-core/src/registers.rs`](../../crates/smcts-core/src/registers.rs) (`L37`) then promote any `Exactness::Proved` clause with `lbd <= 2` permanently into append-only `R-_core`, and [`crates/smcts-core/src/machine_conflict.rs`](../../crates/smcts-core/src/machine_conflict.rs) (`L169-L170`) allows those clauses to halt with `HaltReason::UnsatProved`.
- **Compounding gap confirmed:** Headline gains through Phase 1-D (`Phase 1-B` `19% -> 68%`, `Phase 1-D` early seeds `69% -> 81.6%` pure policy) came from observations, teacher labels, and weight training — not yet from cross-task clause or skill memory held across identical weights.

## 4. Decisions for Phase 2

### Adopt

1. **Fix `cegar.rs:94` and split `R-_core`.** Keep `R-_core^exact` append-only strictly for verified concrete `(state, action)` facts. Move generalized cell/predicate clauses to retractable `R-_core^conjecture` with an `O(affected)` reverse index from atom/version to dependent clauses so contradictions or model retrains demote only affected clauses.
2. **Adopt the 4-part compounding bar for `X3` and `X5`.** Require (a) falling compute `C(n)` on held-out tasks with CI excluding `0`, (b) no sawtooth reset across model retrains, (c) shadow-verified unsound-prune rate `<= δ`, and (d) gain disappearing when clause/skill memory is wiped under identical model weights.
3. **Apply the Asymmetry Lemma to shadow verification.** Focus cheap verifier checks on `R-`-pruned actions weighted by clause support count, using fast one-contradiction refutation rather than multi-hundred-sample e-process certification.
4. **Stop treating static conformal `δ / H` margins as soundness proofs inside adaptive search.** Planner optimization selects overestimated transitions (optimizer's curse); use exact verification or sequential anytime-valid audits where verifiers are expensive.

### Reject or defer

1. **Per-atom online Bernoulli e-process certification loop** — rejected for `smcts` online planning due to the `189`-`1,284` clean-sample requirement per atom and unresolved encoder-drift budget exhaustion.
2. **Standalone `$30` `S0` synthetic gridworld detour** — deferred; it tests a sample-starved regime that does not match `smcts`'s verifier-driven loop or current `< 0.5%` Crafter rejection rate (which triggers the proposal's own kill criterion `K5`). Test retractable generalized clauses on high-rejection domains (`Zendo-XL`, `Dialogue-Constraints`, `Metamath`) instead.
