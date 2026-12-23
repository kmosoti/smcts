# Egg incubator spike

Exploratory code that measures the claims behind the "Egg" incubation world. It is its own Cargo workspace, so its donor crates (`stateright`, `varisat`, `egglog`, `proptest`) never enter the `smcts` dependency graph, and CI does not build it. Findings: [phase2-egg-corroboration.md](../../docs/experiments/phase2-egg-corroboration.md).

```bash
cd spikes/egg-incubator
cargo run --release --locked -- ratchet   # what should survive a death?
cargo run --release --locked -- band      # reachable versus winnable worlds
cargo run --release --locked -- shrink    # trace shrinking versus finding the cause
cargo run --release --locked -- donors    # varisat, egglog, and reordered macros
cargo run --release --locked -- soul      # architect / falsifier / prover loop on Metamath
```

Seeds are fixed. `results/` holds the output quoted in the findings; only timing fields change between runs.
