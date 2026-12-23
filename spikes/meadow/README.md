# Meadow spike

A shared grid world where agents bump into each other, watch each other, and talk. Its own Cargo workspace. No `smcts` crate depends on it, and `cargo xtask world` tests it in CI. Rules, gates, and findings: [phase2-meadow-world.md](../../docs/experiments/phase2-meadow-world.md).

```bash
cd spikes/meadow
# arguments: [identify] [rules] [talk] [seed] [tuition] [proper]
cargo run --release --locked -- watch 1 2 1 7                   # watch one world as text
cargo run --release --locked -- gates 1 2 1 300000 60 1         # version 2, Brier exam
cargo run --release --locked -- deafened 1 2 1 300000 60 1      # what is said versus time spent talking
cargo run --release --locked -- selection 1 2 1 300000 960 1    # which pay makes teaching evolve
cargo run --release --locked -- tune
cargo run --release --locked -- scale 1 2 1 500000 60 1         # larger maps, regions
cargo run --release --locked -- cost 1 2 1 500000 60 1          # time per agent-turn
cargo run --release --locked -- outsider 1 2 1 300000 960 1     # catches private codes
# The project's neural model as the player. Slow first build.
cargo run --release --locked --features instinct -- instinct 1 2 1 0 60 1
cargo run --release --locked --features instinct -- denoise 1 2 1 0 60 1
cargo run --release --locked --features instinct -- gauge 1 2 1 0 60 1      # is the noise reading a true gauge of understanding
cargo test --release --locked                                   # discoveries and recorded results
```

Seeds are fixed and output is JSON lines. `results/v1/selection.jsonl` predates the seventh trait and reproduces only at the commit that added it; everything else reproduces from the current code, except the timings in `results/v3/cost.jsonl`.
