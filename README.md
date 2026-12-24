# `smcts`

`smcts` is an experimental Rust workspace (`0.1.0`) implementing a Stratified Model-Constructing Transition System: a small neural world model paired with symbolic search, failure memory, and deterministic verifiers. Phase 0 used no ML weights; Phase 1 added a `1.5M`-parameter model; Phase 2 is specified and not yet started.

## Long-Term Goal and Phase 0 Rationale

Autoregressive token prediction scales by brute-force parameter count and still fails when plans span long horizons, backtrack across failed subgoals, or require strict consistency over state history. Our long-term goal is a general-purpose conversational neuro-symbolic model built on Stratified 2RA and SMCTS mechanisms: decoupling forward speculative commitments (`R+`), monotonic conflict memory (`R-`), and causal provenance (`R^pi`) across an explicit grounding boundary.

Phase 0 tests the structural claims of this architecture before spending compute on Phase 1 neural JEPA weights (`E7`). Instead of expensive video or physical robotics simulators, Phase 0 uses two fast, deterministic CPU testbeds:

- **Crafter (BALROG-compatible 2D grid and tech-tree survival).** Measures long-horizon subgoal clamping (`WoodTable`, `StonePickaxe`, `IronPickaxe`, `SurvivalHazard`) at over `10,000` steps per second on one CPU core.
- **Zendo (inductive rule discovery).** Tests counterexample-guided conflict learning and hypothesis revision on koan structures with zero ambiguity in ground truth.

An adjustable-error surrogate world model (`epsilon in {0, 0.01, 0.03, 0.1}`) injects deterministic transition blind spots and false affordances so ablations can confirm or falsify each structural claim with paired bootstrap 95% confidence intervals (`H0` through `H4`).

## Quickstart

```bash
# Run workspace formatting, clippy, unit tests, architecture checks, and LOC limits
cargo xtask verify

# Execute one seeded episode on Crafter or Zendo
cargo run -p smcts-harness -- run --env crafter --config A3 --epsilon 0.03 --budget 128 --seed 7

# Run the preregistered pilot matrix and compute H0..H4 bootstrap confidence intervals
cargo run -p smcts-harness -- pilot --out runs/
cargo run -p smcts-harness -- report --in runs/ --out runs/report.json
```

### Metamath testbed

A proof-search world built on the propositional part of [`set.mm`](https://github.com/metamath/set.mm). It uses no neural network yet.

```bash
# Check every fixture proof with the kernel and every statement with truth tables
cargo run --release -p smcts-harness -- metamath verify

# Run the non-neural baselines and evaluate the acceptance gates
cargo run --release -p smcts-harness -- metamath probe --split dev --out runs/mm

# Same world with only the first 400 theorems available as lemmas (harder)
cargo run --release -p smcts-harness -- metamath probe --split train --stride 12 --lemma-cap 400

# Export found proofs so an outside verifier such as metamath-knife can check them
cargo run --release -p smcts-harness -- metamath export --in runs/mm/probe.jsonl --out runs/mm/found.mm
```

### Checks

`cargo xtask verify` runs everything CI runs. The stages can be run alone: `cargo xtask policy` (format, architecture, ledger, discovery register, commit rules), `cargo xtask test`, `cargo xtask neural`, and `cargo xtask world` (the shared world and its recorded results).

Heavy Phase 0 soak tests (`PROPTEST_CASES=10000 cargo xtask soak`) and full pilot sweeps run on ephemeral CPU-only GCP Spot VMs rather than local developer laptops.

## Repository Layout

```text
crates/
  smcts-core/       # #![no_std] + alloc Sans-I/O state machine (R+, R-_core, R-_cache, R^pi)
  smcts-verifier/   # Crafter, Zendo & Metamath worlds with deterministic verifiers
  smcts-jepa/       # Continuous R^24 embeddings, CEM planner, grounded I5 energy, epsilon traps
  smcts-bridge/     # Hybrid CEGAR (D_max = 4) cell bisection & conformal safety bounds
  smcts-harness/    # CLI (`smcts`), 9-config ablation matrix, JSONL telemetry, bootstrap report
xtask/              # Pure-Rust CI, architecture DAG, LOC (<= 350), and trust-boundary checks
docs/               # Theory synthesis, architecture specs, hypotheses, ADRs, g15 readiness
spikes/             # Exploratory code in its own workspaces; never a dependency
verification/       # Trust-boundary policy and the `set.mm` propositional fixture
```

## Documentation Map

- [Stratified 2RA and SMCTS Theory](docs/research/00-stratified-2ra-theory.md)
- [Sans-I/O Architecture](docs/architecture/01-sans-io-architecture.md)
- [Delivery Sequence (M0 Epics and Tasks)](docs/architecture/02-delivery-sequence.md)
- [Preregistered Hypotheses and Ablations](docs/experiments/hypotheses.md)
- [Phase 1-D and Phase 2 Handoff](docs/experiments/phase1d-phase2-handoff.md): findings so far, how sure we are, and what is open
- [Phase 2 Architecture](docs/architecture/04-phase2-stratified-runtime.md), [Preregistration](docs/experiments/phase2-preregistration.md), and [Peer Review](docs/experiments/phase2-peer-review.md)
- [Metamath Testbed: Contract, Gates, and Results](docs/experiments/phase2-metamath-testbed.md)
- [Phase 2 Iteration Proposal](docs/experiments/phase2-iteration-proposal.md) (not adopted) and [Egg Incubation World: What Holds Up](docs/experiments/phase2-egg-corroboration.md)
- [Discovery Register](docs/experiments/DISCOVERIES.md): what we know and the test that protects it
- [Meadow: a Shared World for Interacting Agents](docs/experiments/phase2-meadow-world.md) (exploratory)
- [Minecraft Lane](docs/experiments/phase2-minecraft-lane.md) (shelved)
- [Citations](docs/evidence/citations.md)
- [Linear Rebase and Frozen-Proof ADR](docs/adr/0001-linear-rebase-frozen-proof.md)
- [Phase 0 Gray-Area Resolutions](docs/adr/0002-phase0-gray-areas.md)
- [G15 Phase 1 Readiness Probe](docs/g15-phase1-readiness.md)
