# Stratified 2RA and SMCTS Theory

## Long-Term Conversational Goal and Phase 0 Scope

Autoregressive language models scale parameter count and context length by brute force, yet long-horizon planning, belief revision under contradiction, and non-monotonic backtracking still fail when intermediate commitments drift. Our long-term objective is a general-purpose conversational neuro-symbolic model grounded in Stratified Two-Way Register Automaton (2RA) and Stratified Model-Constructing Transition System (SMCTS) mechanisms. Rather than predicting every token inside one undifferentiated weight matrix, the architecture separates verified subgoal commitments (`R+`), monotonic conflict memory (`R-`), and causal provenance (`R^pi`), while steering a continuous world model across an explicit assurance and grounding boundary.

Phase 0 isolates and stress-tests these structural claims in Rust (`0.1.0`, zero neural weights) before training a Phase 1 Joint-Embedding Predictive Architecture (JEPA) on GPU (`E7`). Instead of slow video or physical manipulation loops, Phase 0 evaluates the architecture on two fast single-core CPU testbeds: a BALROG-compatible Crafter survival and crafting grid (`>= 10,000` steps per second) and a Zendo inductive rule-discovery oracle. An adjustable-error surrogate world model (`epsilon in {0, 0.01, 0.03, 0.1}`) injects deterministic transition blind spots and false affordances so controlled ablations can confirm or refute each theoretical claim.

## Reclassifying the Formalism: From 2RA to SMCTS

Classical Two-Way Register Automata (Kaminski and Francez 1994; Neven, Schwentick, and Vianu 2004) hold a fixed count of scalar registers over an infinite alphabet under equality checks, and their emptiness problem is undecidable via Minsky counter reductions. Structurally, our runtime does not store fixed scalar registers: `R+` is an unbounded pushdown stack of speculative frames, and `R-` is a growing clause lattice. Mapping the machine onto Well-Structured Pushdown Systems (WSPDS) and the Model-Constructing Satisfiability Calculus (MCSat) yields decidable termination machinery whenever `R-` operates over a finite predicate vocabulary, a bounded algebraic cell decomposition (`D_max = 4`), or a widening operator.

We therefore formalize the runtime as a Stratified Model-Constructing Transition System:

```text
M = (Q, A, <R+, R-_core, R-_cache, R^pi>, E, Delta)
```

Here `Q` is the finite control mode set (`Propose`, `Verify`, `Analyze`, `Refine`, `Halt`), `A` is a finite or finitely refinable vocabulary of grounded predicates and hyperrectangle cells, `E = (Enc, Pred_phi, Cost)` is the continuous world-model engine, and `Delta` enforces six transition rules (`Clamped-Rollout`, `Verify-Push`, `1-UIP-Learn`, `Budget-Defer`, `CEGAR-Split`, `Scheduled-Forget`).

## Five Peer-Reviewed Hazards Resolved in Phase 0

1. **Consistency vs. terminal entailment (`I1`).** A partial speculative stack `R+_t` leaves conflict variables unassigned, so requiring `R+_t |= R-_t` mid-plan fails at `t = 0`. Following Abstract DPLL(T) and MCSat, non-conflict steps enforce non-falsification consistency (`R+_t U R-_core U R-_cache != bot`), strengthening to full entailment `R+_final |= R-_final ^ G` only at `Halt(Solved)`.
2. **Two-tiered conflict store and budget deferral (`I4`).** Retaining every learned clause forever induces Pareto-Levy heavy-tailed SAT slowdowns, while permanently banning a continuous subgoal after a finite rollout timeout breaks probabilistic completeness. We split `R-` into an immutable join-semilattice `R-_core` (holding only deductively `Proved` clauses with Literal Block Distance `LBD <= 2`) and a bounded `R-_cache`. The cache stores high-LBD lemmas and `Budget(u32)` rollout deferrals, evicting on a strictly increasing schedule or flushing entries when budget `B` increases.
3. **1-UIP asserting cuts, chronological backtracking, and phase saving (`I3`, `I6`).** Jumping to the highest decision level fails to force unit propagation unless conflict analysis walks `R^pi` backward to a First Unique Implication Point (1-UIP) asserting clause. When neural rollouts are expensive, chronological backtracking (`ChronoBT`, Möhle and Biere 2019) to `conflict_level - 1` with level-filtered trail compaction and context-keyed phase saving preserves orthogonal verified subgoals. To prevent lazy literal invention during 1-UIP analysis, `PredicateArena` and `R^pi` register all segment fluents, actions, and cells eagerly at `Verify-Push`.
4. **Grounded energy repulsion and conformal safety (`I5`).** Unanchored repulsive energy barriers (`+repulse / dist`) produce non-integrable distributions that push gradient or Cross-Entropy Method (CEM) optimizers into out-of-distribution (OOD) hallucinations (Du, Li, and Mordatch 2020). Grounding repulsion with a quadratic positive manifold prior (`E_prior(z)`) plus bounded Gaussian kernels and distribution-free conformal quantile margins (`q_hat(delta_bar)`) keeps `exp(-E(z))` integrable over `R^24`.
5. **Spurious conflicts and Hybrid CEGAR (`D_max = 4`).** Coarse discrete abstractions conflate feasible and infeasible continuous regions. When `R^pi` witnesses show both feasible and infeasible concrete points inside one cell, `CEGAR-Split` bisects the continuous cell up to `D_max = 4` instead of permanently banning the coarse parent symbol.

## Bridge to Phase 1 JEPA and Conversational Scaling

Once Phase 0 confirms structural gains across the Crafter and Zendo ablations (`H0` through `H4`), Phase 1 (`E7`) replaces the deterministic surrogate with a learned JEPA predictor (`theta_t` progression block plus object-centric latents). That phase trains on `500` Colab Compute Units and `g15-01` CUDA `sm_86`. Longer term, the same four-register separation carries over to conversational domains by treating discourse commitments as `R+`, verified factual or policy constraints as `R-_core`, and retrieval or tool-call justifications as `R^pi`.
