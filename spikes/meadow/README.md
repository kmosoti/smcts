# Meadow spike

A shared grid world where agents bump into each other, watch each other, and talk. Its own Cargo workspace; CI does not build it and no `smcts` crate depends on it. Rules, gates, and findings: [phase2-meadow-world.md](../../docs/experiments/phase2-meadow-world.md).

```bash
cd spikes/meadow
# arguments: [identify] [rules] [talk] [seed] [tuition] [proper]
cargo run --release --locked -- watch 1 2 1 7                   # watch one world as text
cargo run --release --locked -- gates 1 2 1 300000 60 1         # version 2, Brier exam
cargo run --release --locked -- deafened 1 2 1 300000 60 1      # what is said versus time spent talking
cargo run --release --locked -- selection 1 2 1 300000 960 1    # which pay makes teaching evolve
cargo run --release --locked -- tune
```

Seeds are fixed and output is JSON lines. `results/v1/selection.jsonl` predates the seventh trait and reproduces only at the commit that added it; everything else reproduces from the current code.
