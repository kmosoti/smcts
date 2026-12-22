# Phase 1 Architecture: Neural JEPA World Model, Conformal Calibration, and `g15-01` Inference

Phase 1 (`M1` / Epic `E7`) replaces the deterministic Phase 0 surrogate (`predict_step`) with a trained Burn `0.22.1` Joint-Embedding Predictive Architecture (JEPA) while preserving every Phase 0 Sans-I/O boundary and `<= 350` LOC file limit.

## 1. Crate & Feature Boundary

```text
smcts-core (#![no_std], zero deps)        <-- UNCHANGED in Phase 1
smcts-verifier (Crafter + Zendo oracles)  <-- UNCHANGED in Phase 1
smcts-bridge (depends only on core)       <-- adds CegarPolicy hysteresis & ConformalSchedule
smcts-jepa (leaf crate)                   <-- adds WorldModel trait + optional `--features neural-burn[,neural-cuda]`
smcts-harness (wires all four)            <-- adds `smcts harvest`, neural checkpoint loader, and live g15 ablation runner
```

- **Default workspace build (`cargo xtask verify`):** Compiles with **zero** `burn` crates enabled so `ubuntu-latest` CI stays fast (`< 2 min`) and deterministic.
- **Neural feature build (`--features neural-burn` / `--features neural-cuda`):** Enables `burn` (`0.22.1`, `std`, `autodiff`, `flex` for CPU smoke tests; `cuda` for Colab training and `g15-01` inference) strictly inside `smcts-jepa` and forwarded by `smcts-harness`. `xtask arch` allowlists optional `burn` dependencies exclusively on `smcts-jepa` (and `smcts-harness` feature forwarding).

## 2. Dataset Contract (`smcts harvest`)

`smcts harvest` runs on an ephemeral CPU-only GCP Spot VM (`c3d-standard-16-lssd`, `nomos-ctl budget` gated) and writes three disjoint, deterministically seeded splits under `<out_dir>`:

- `train.jsonl` — Mixed-policy Crafter (`WoodTable`, `StonePickaxe`, `IronPickaxe`, `SurvivalHazard`) and Zendo (`SingleFeature`, `Conjunctive`, `ParityAndColor`, `RelationalCount`) transitions mixing oracle-guided progress, exploratory random walks, and deliberate trap/hazard failures so the world model sees both safe and unsafe dynamics.
- `val.jsonl` — Held-out seeds for early stopping, SIGReg loss curves, and one-step / `H = 5` rollout MSE monitoring.
- `d_cal.jsonl` — **Sealed calibration split** (`>= 2,000` trajectories across unseen seeds) never touched during training; used strictly after weights freeze to compute the empirical split-conformal quantile `q_hat(delta_bar)` and verify SIGReg norm statistics (`G12`).
- `manifest.json` — Seed ranges, split counts, schema version (`smcts.trajectory.v1`), and SHA-256 checksums for every split file.

Each JSONL line encodes one transition (`TrajectoryRecord`):

```json
{
  "schema": "smcts.trajectory.v1",
  "env": "crafter",
  "task": "IronPickaxe",
  "episode_id": 42,
  "seed": 10042,
  "step": 17,
  "obs_features": [/* 24 normalized floats matching embed.rs */],
  "local_patch": [/* 5x5 = 25 tile IDs (0..=13) for Crafter; empty for Zendo */],
  "action": 5,
  "next_obs_features": [/* 24 normalized floats */],
  "next_local_patch": [/* 5x5 = 25 tile IDs or empty */],
  "reward": 0.12,
  "progress": 0.35,
  "feasible": true,
  "terminal": false
}
```

Staged to `gs://moiric-offload-cache/staging/smcts/phase1-data/` (`0.00/GB` intra-region `us-central1`).

## 3. Compact Neural JEPA Model (`smcts-jepa`, `~2M-4M` Params)

Designed for fast Colab GPU training (`< 30 CU` expected, hard ceiling `500 CU`) and low-VRAM `g15-01` inference (`< 256 MiB` active VRAM inside the `4,096 MiB` ceiling):

- **Latent space (`NEURAL_LATENT_DIM = 64`):**
  - `E_theta` (Encoder): Embeds `obs_features (24)` + optional Crafter `5x5` tile embeddings (`25 x 8`) through a 3-layer residual MLP / compact Conv1D-2D trunk (`hidden = 512`, GELU + LayerNorm) into `z_t in R^64`.
  - `theta_t` (Progression readout, `4` dims): Dedicated slice `z_t[60..64]` trained with an auxiliary monotonic progress / temporal ordering loss so `R+` and `R^pi` observe directional task progression.
  - `P_phi(z_t, a_t)` (Action-conditioned predictor): Takes `concat(z_t, one_hot(a_t, 17))` through a 3-layer residual MLP (`hidden = 512`) predicting residual `delta_z`, returning `z_hat_{t+1} = z_t + delta_z` and scalar reward/feasibility score.
- **Training objective (`LeWM` + `SIGReg`):**
  ```text
  L_total = L_pred(H=5 multi-step MSE) + lambda_sigreg * SIGReg(Z_batch) + lambda_prog * L_progress
  ```
  `SIGReg` projects each batch onto `M = 64` seeded random unit directions in `R^64` and minimizes the Epps-Pulley characteristic-function distance to `N(0, 1)`, preventing representation collapse without stop-gradient EMA hacks or pixel decoders.
- **Bridge projection (`R^64 -> R^24`, resolving `G11`):**
  After training freezes, compute a deterministic `24 x 64` orthonormal projection matrix `W_proj` (top-24 principal directions over `train.jsonl` latents, scaled to `[0, 1]` using `train.jsonl` percentiles) stored inside the checkpoint so `smcts-bridge` operates on genuine learned `HyperCell` regions without changing `CELL_DIM = 24`.
- **Portable checkpoint (`smcts-jepa.ckpt.json` / `.bin`):** Stores architecture hyperparameters, `W_proj`, `D_cal` conformal quantile `q_hat`, empirical `||z||_2` mean/p95/p99 (`G12`), and raw `f32` / `f16` weight tensors with SHA-256 digest.

## 4. Bridge & Energy Refinements (Addressing Phase 0 Emergence)

1. **Hysteresis-gated CEGAR (`smcts-bridge`, `H3-fragmentation`):**
   Extend `classify_and_refine` with `CegarPolicy { min_pos_witnesses, min_neg_witnesses, min_separation_ratio }`. Default Phase 1 policy requires at least `2` feasible and `2` infeasible witnesses with normalized centroid separation `>= 0.15` before splitting (falling back to `Exactness::Budget(0)` deferral below threshold), preventing the cell-fragmentation blowup observed in Phase 0 `C2 vs. C1`.
2. **Budget-annealed conformal radius & subgoal-anchored prior (`smcts-jepa` / `smcts-bridge`, `H4-pareto`):**
   Add `ConformalSchedule` mapping budget tier `B in {64, 128, 256}` to effective radius `q_eff(B)` (full `q_hat` at `B = 64`, annealed toward `0.5 * q_hat` at `B = 256` if narrow corridors block progress) and allow `mu_prior` to blend global Gaussian origin with the active `R+` clamped subgoal `z_clamp` while strictly preserving `I5` (`lambda_prior > 0`, bounded repulsive kernels).

## 5. Execution & Verification Pipeline

1. **Local `0 CU` pre-flight:** `cargo xtask verify` (default CPU features) + `cargo test -p smcts-jepa --features neural-burn` tiny synthetic batch smoke test verifying finite gradients, SIGReg loss decrease, and checkpoint round-trip.
2. **Colab GPU training (`<= 500 CU` ceiling, via `/home/kmosoti/Development/colab-rust-ml`):** Rootless `youki` build (`GLIBC <= 2.39`), `colab usage` pre-flight, ephemeral `L4`/`A100` run pulling dataset from GCS, saving checkpoint + `D_cal` calibration metrics back to GCS/local, followed by `colab sessions` confirming `Active assignments: 0`.
3. **`g15-01` CUDA `sm_86` live ablations:** Build `smcts` for `g15-01` (`CUDA 13.5`, `glibc 2.44`), execute under `g15-edge-ops` (`1350 MHz` lock, `amd-pstate-epp=performance`, `EXIT`-trapped lease verifying `0 MiB` VRAM idle), run `B0..D2` neural ablations with `smcts report`, and stream live telemetry to the 30 FPS A2UI web observatory and FabricO11y Spindle.
