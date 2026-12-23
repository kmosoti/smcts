# `smcts` Scientific Experiment Ledger

This ledger is the append-only scientific record for `smcts`, pairing the GitHub source repository (`kmosoti/smcts`) with public Hugging Face Hub model/dataset repositories and immutable Google Drive cold archives. Every hypothesis verdict, trained weight checkpoint, dataset shard, hardware telemetry trace, and emergent finding links back to an exact `git_sha`, Hugging Face commit SHA, and SHA-256 content hash.

- **Machine-readable source of truth:** [`docs/experiments/ledger.jsonl`](ledger.jsonl) (strictly append-only; enforced in CI by `cargo xtask ledger-check`).
- **Paired Hugging Face Model Repo:** https://huggingface.co/kmosoti/smcts-jepa (Phase 1: `c6d77096eab13f9a1cece41cdcdfe193b8f6aa15` · Phase 1-A: `3d781aef3ea0bb4d07c50007616667ec94046b6b`)
- **Paired Hugging Face Dataset Repo:** https://huggingface.co/datasets/kmosoti/smcts-datasets (Phase 1: `4cfc6010d86bdfac51f2300bacffa8463c3576c2` · Phase 1-A Trajectories: `124a89ff2507f5fdedf25918b04287e4eb0ea3f4` · Phase 1-A Evals: `91a0fd05f4fe8e5e65a9c8ad561eb325a01b6663`)
- **Phase 1-A Synthesis & Phase 1-B/2 Blueprint:** [`docs/experiments/phase1a-multidimensional-synthesis.md`](phase1a-multidimensional-synthesis.md)
- **Cold Archive (Google Drive + SQLite Catalog):** `moiric-google-drive:moiric-hub/backups/smcts/` indexed in `~/.local/state/archive-run-data/catalog.sqlite3`

## Paired Repository Topology

| Artifact Class | GitHub (`kmosoti/smcts`) | Hugging Face Hub | Cold Backup (Google Drive) |
|---|---|---|---|
| Source, specs, tests, ledger metadata | Authoritative (`develop` / `main`) | Mirrors `ledger/ledger.jsonl` + Model/Dataset Cards | Included via git SHA provenance |
| Harvested trajectories & sealed `D_cal` | SHA-256 digests only (`ledger.jsonl`) | `datasets/kmosoti/smcts-datasets` (`phase1-trajectories/`, `phase1a-trajectories/`) | Manifest archived (`EXP-2026-12-22-005.tar.zst`) |
| Trained Burn `0.22.1` SIGReg checkpoints | SHA-256 digests only (`ledger.jsonl`) | `kmosoti/smcts-jepa` (`phase1/EXP-2026-12-22-003/`, `phase1a/`) | Sealed `.tar.zst` (`1rmM1y6dTVZryJ4l-8lz5ziCMGLhII0Hy`) |
| Pilot JSONLs, CIs, `g15-01` GPU telemetry | SHA-256 digests + summary docs | `datasets/kmosoti/smcts-datasets` (`phase0-pilot/`, `phase1-neural-pilot/`, `phase1a-evals/`) | Sealed `.tar.zst` (`EXP-2026-12-21-001` & `-005`) |

## Scientific Tracking Rules (CI-Enforced)

1. **Append-only immutability.** Never edit or delete historical entries in `ledger.jsonl`. `cargo xtask ledger-check` compares against `BASE_REF` in CI and fails if any existing line is modified or removed. Failed or confounded runs (such as `EXP-2026-12-22-004`) remain permanently to prevent survivorship bias.
2. **Five-state epistemic honesty.** Every run carries one of `passed`, `failed`, `not_run`, `skipped`, or `inconclusive`. Every preregistered hypothesis verdict carries `supported`, `falsified`, or `inconclusive` backed by paired bootstrap 95% CIs (`N_boot = 2000`).
3. **Cryptographic cross-repo provenance.** Record exact `git_sha`, 64-hex-char `sha256` digests for every input/output artifact, immutable 40-hex-char Hugging Face `revision` SHAs, and Drive archive SHA-256s + IDs.
4. **Separate raw blobs from git.** Multi-megabyte JSONL traces, checkpoints, and videos live on Hugging Face Hub, GCS staging (`7d` TTL), and Google Drive cold archives — never committed into git.

## Run Registry

| `run_id` | Phase | Kind | `git_sha` | Hardware | Duration | Cost | Status | Paired HF / Drive Provenance |
|---|---|---|---|---|---:|---|---|---|
| `EXP-2026-12-21-001` | `M0` | Soak + Surrogate Pilot (`5,184` recs) | `fede1d39` | GCP Spot `c3d-standard-16-lssd` | `243s` | `~$0.014` / `0 CU` | `passed` | [HF `phase0-pilot`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/4cfc6010d86bdfac51f2300bacffa8463c3576c2/phase0-pilot) · Drive `1e6tERsZ...` (`2c676e1f...`) |
| `EXP-2026-12-22-002` | `M1` | Harvest (`51,176` trans) + CUDA Build | `2befca6d` | GCP Spot `c3d-standard-16-lssd` | `368s` | `~$0.021` / `0 CU` | `passed` | [HF `phase1-trajectories`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/4cfc6010d86bdfac51f2300bacffa8463c3576c2/phase1-trajectories) (`4cfc6010`) |
| `EXP-2026-12-22-003` | `M1` | Neural JEPA Train + `D_cal` Cal (`0.66M`) | `d6f9ba6` | Colab `Tesla T4` (`sm_75`) | `104.9s` | `$0` / `0.000 CU` obs (`~0.04` est) | `passed` | [HF `smcts-jepa`](https://huggingface.co/kmosoti/smcts-jepa/tree/c6d77096eab13f9a1cece41cdcdfe193b8f6aa15/phase1/EXP-2026-12-22-003) (`c6d77096`) · **Errata:** `d6f9ba6` is the verifier commit before `ed8fda7` |
| `EXP-2026-12-22-004` | `M1` | Edge CUDA Smoke (`80` eps) | `d1f94814` | `g15-01` `RTX 3050 Ti` (`1350 MHz`) | `2.7s` | `$0` / `0 CU` | `inconclusive` | **Confounded (kept for provenance):** caught oracle fallback hiding neural hallucinations; `d1f94814` amended to `ed8fda7` (not in `develop` ancestry) |
| `EXP-2026-12-22-005` | `M1` | Live Neural Ablations (`480` eps / `1,440` recs) | `41820104` | `g15-01` `RTX 3050 Ti` (`1350 MHz`) | `37.4s` | `$0` / `0 CU` | `passed` | [HF `phase1-neural-pilot`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/4cfc6010d86bdfac51f2300bacffa8463c3576c2/phase1-neural-pilot) · [HF model receipt](https://huggingface.co/kmosoti/smcts-jepa/tree/c6d77096eab13f9a1cece41cdcdfe193b8f6aa15/phase1/EXP-2026-12-22-005) · Drive `1rmM1y6d...` (`e7af08d1...`) · **Errata:** Hypothesis verdicts withdrawn in `EXP-2026-12-22-006`; `H0 = falsified` (`0.6875`) |
| `EXP-2026-12-22-006` | `M1A` | Audit Erratum & Verdict Withdrawal | `7377c439` | Local Audit (`fedora-blade`) | `0s` | `$0` / `0 CU` | `inconclusive` | Withdrew `EXP-2026-12-22-005` `H1–H4` verdicts; recorded `EXP-003`/`-004` git ancestry errata; spec commit `e2647a1c`; see [`phase1a-multidimensional-synthesis.md`](phase1a-multidimensional-synthesis.md) |
| `EXP-2026-12-22-007` | `M1A` | 6-Gate Verify + CUDA Build + Harvest (`298,595` trans) | `7377c439` | GCP Spot `c3d-standard-16-lssd` | `478s` | `~$0.027` / `0 CU` | `passed` | [HF `phase1a-trajectories`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/124a89ff2507f5fdedf25918b04287e4eb0ea3f4/phase1a-trajectories) (`124a89ff`) · `manifest`: `4b373dfd...` · `117.6 MiB` `GLIBC_2.39` · `0` orphans |
| `EXP-2026-12-22-008` | `M1A` | 10-Checkpoint Training Matrix (`M1..M6`) | `7377c439` | Colab `NVIDIA L4` (`23 GiB`) | `4,785s` | `$0` / `3.44 CU` (`3,863.34` left) | `passed` | [HF `phase1a` models](https://huggingface.co/kmosoti/smcts-jepa/tree/3d781aef3ea0bb4d07c50007616667ec94046b6b/phase1a) (`3d781aef`) · `M2` `p99=9.08–9.21`; `M6` raw MSE collapse diagnosed in `-009` |
| `EXP-2026-12-22-009` | `M1A` | Weight Autopsy + 11×`24`-Seed Matrix (`33,408` eps) | `7377c439` | `g15-01` `RTX 3050 Ti` (`1350 MHz`) | `6,375s` | `$0` / `0 CU` | `passed` | [HF `phase1a-evals`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/91a0fd05f4fe8e5e65a9c8ad561eb325a01b6663/phase1a-evals) (`91a0fd05`) · `autopsy_p1a.json` (`75f8aadd...`) · `9,602,631` batch calls · `100–104 MiB` VRAM · `32/32` HF blobs verified |
| `EXP-2026-12-22-010` | `M1A` | 3×`48`-Seed Confirmations (`07a/b/c`, `18,048` eps) | `7377c439` | `g15-01` `RTX 3050 Ti` (`1350 MHz`) | `3,323s` | `$0` / `0 CU` | `passed` | [HF `phase1a-evals`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/91a0fd05f4fe8e5e65a9c8ad561eb325a01b6663/phase1a-evals) (`91a0fd05`) · `4,985,520` batch calls · `M2` `A3 OOD` `4,847×` drop vs `M1` |

> **Rebase provenance note (`PR #38`):** Pre-rebase PR commit `7377c439134e` (recorded in immutable `ledger.jsonl` rows `EXP-2026-12-22-006` through `EXP-2026-12-22-010`) landed on `develop` via rebase-merge as `76a716b51156801df9fa78e256c5059b7afe008d`, and withdrawal spec commit `e2647a1c` landed as `3e643f00c5d10c8f0ea57581897d56529b209939`. `xtask ledger-check` resolves this mapping and requires `BASE_REF` ancestry for newly appended rows so future rebase-merges cannot rewrite cited SHAs.

## Preregistered Hypothesis Ledger

> **Phase 1-A status:** All Phase 1 neural hypothesis verdicts from `EXP-2026-12-22-005` remain **withdrawn** (`EXP-2026-12-22-006`). Unconfounded Phase 1-A outcomes (`EXP-2026-12-22-007`–`010`) are summarized below and analyzed in [`phase1a-multidimensional-synthesis.md`](phase1a-multidimensional-synthesis.md).

| ID | Description | Latest Evidence (`run_id`) | Status | Quantitative Summary (`B = 256` / All Rungs) |
|---|---|---|---|---|
| `H0` | `A3` baseline sanity (`eps = 0`) | `EXP-2026-12-21-001` / `-009` / `-010` | `supported` (Phase 0) / **`falsified` (Phase 1 & 1-A)** | `48/48` (`1.0000`) on Phase 0 surrogate; `0.026–0.073` across all Phase 1-A sweeps |
| `H1` / `H1-neural` | `R+` subgoal clamping vs flat CEM (`B0`) | `EXP-2026-12-22-010` | `inconclusive` | `48`-seed `A3 vs B0`: `+0.58%` to `+0.69%`, `p_holm = 1.000` (`M1 B0 WT = 25/48` vs `A3 = 13/48`) |
| `H2` / `H2-neural` | `R^pi` 1-UIP + ChronoBT + PhaseSave (`A3` vs `A1`/`A2`) | `EXP-2026-12-22-009` / `-010` | `supported` (`M3` `24`-seed) / `inconclusive` (`48`-seed Holm) | `M3` (`24`-seed): `+4.44%`, `p_holm = 0.0450`; `48`-seed `07a/b/c`: `+2.44%` to `+3.54%`, `p_raw = 0.0045–0.0145`, `p_holm = 0.1304–0.4203` (inflated by `18` empty `eps != 0` slots in `report.rs`); `A1 == A3` |
| `H3` / `H3-entangled` | Two-tiered `R-` + Hysteresis CEGAR (`C2` vs `C1`) | `EXP-2026-12-22-010` | `inconclusive` | `A3` `mean_cegar_splits = 0.00` across `07a/b/c`; `C1` differed (`133–176` eps) via depth-0 hard blocking (`core_loop.rs:130`); `p_holm = 1.000` |
| `H4` | Grounded `I5` + conformal padding (`D2` vs `D1`) | `EXP-2026-12-22-010` | `inconclusive` (directional WT lift) | `D2` beat `D1` on `WoodTable` across all `48`-seed sweeps (`13 vs 2`, `7 vs 0`, `8 vs 0`); `D2_ANNEALED` spiked to `5.914` OOD/ep on `07b` (`seed = 319`); `p_holm = 1.000` |
| `N1` | Unconfounded `A3` vs `RANDOM` / `NO_ENERGY` / `ORACLE` | `EXP-2026-12-22-010` | **`falsified` vs `RANDOM`** / `inconclusive` vs `NO_ENERGY` | `A3 vs RANDOM`: `-6.08%` to `-6.77%`, `p_holm = 0.0165–0.0170` (`Zendo RANDOM = 73/192` vs `A3 = 14–18/192`; `WT RANDOM = 0/48`) |
| `N2` | Denoiser residual penalty (`DENOISER_NO_ENERGY` vs `NO_ENERGY`) | `EXP-2026-12-22-009` / `-010` | `inconclusive` | `03a–03c` WT `4/24` vs `2/24`; `07b`: `+1.04%`, `p_holm = 1.000`; `07c`: `-0.26%`, `p_holm = 1.000` |
| `N3` | Seeded `H=5/10` + radial chi-sq SIGReg + PCA | `EXP-2026-12-22-008` / `-010` | `supported` (tail & OOD) | `M2` `p99_norm`: `40.27 -> 9.08–9.21`; `A3 OOD`: `75.732 -> 0.016/ep` (`4,847×` drop vs `M1` under tighter `norm_cap` `12.0` vs `20.98`) |
| `N4` | Symbolic subgoal target anchors (`current -> terminal -> subgoal`) | `EXP-2026-12-22-009` | `inconclusive` (directional `M2` lift) | `M2 POT_DEN WT`: `0/24` (current) -> `1/24` (terminal) -> `4/24` (subgoal); `SP/IP/SH = 0/48` |
| `N5` | Multi-model ensemble disagreement stopping | `EXP-2026-12-22-009` | **`falsified`** (basis mismatch, `EM-008`) | `206,880` (`M2`) and `206,899` (`M6`) stops collapsed Neural `WT` to `0/24` (`NoEnergy` controls bypassed via empty slice) |
| `N6` | Isolated (`M2`) vs FiLM/SwiGLU (`M6`) shared core | `EXP-2026-12-22-009` / `-010` | **`falsified`** (Zendo collapse, `EM-007`) | `M6` shrank Zendo `id_mse` `10.2×` (`0.3313 -> 0.0326`, `norm_mse = 0.9765`); `M2` hit `1.000` Crafter `wAU` |
| `G11` | Real sealed `D_cal` split-conformal quantile | `EXP-2026-12-22-008` | `supported` (separate `L2` / `L_inf`) | `M2_s2026`: `d_cal_quantile = 0.7176`, `d_cal_linf_quantile = 0.3667` across `28,769` transitions |
| `G12` | Real SIGReg isotropic Gaussian manifold geometry | `EXP-2026-12-22-008` | `supported` (`EM-005` closed on `M2`) | `M2`: `mean_norm = 7.23–7.34`, `std = 0.61–0.63`, `p99 = 9.08–9.21`, `EP = 0.0046–0.0082` |

## Emergence & Anomaly Log

| ID | Discovered In | Phenomenon | Quantitative Evidence | Architectural Follow-Up |
|---|---|---|---|---|
| `EM-001` | `EXP-2026-12-21-001` | `A2` Non-Chrono Compute Inversion | At `eps=0.10`, `A2` burned `1,334` evals (`+37%` worse than `B1`); `A3` ChronoBT+PhaseSave flipped to `831` (`-37.7%`) | Phase 1 neural confirmation **withdrawn** pending unconfounded `N1` rerun (CEM multipliers removed) |
| `EM-002` | `EXP-2026-12-21-001` | `H4` Safety-vs-Completability Pareto Frontier | Fixed conformal `D2` dropped `IronPickaxe` solve rate (`55.6% -> 40.3%`) while cutting OOD `3.9×` | Phase 1 `D2_ANNEALED` lift **withdrawn** pending unconfounded `N1`/`N4` rerun (`p99` unified, single pad) |
| `EM-003` | `EXP-2026-12-21-001` | `H3` Eager CEGAR Fragmentation | Splitting on `1` pos + `1` neg witness doubled `R-_core` (`3.95 -> 6.73`) and spiked OOD (`0.33 -> 1.50`) | Hysteresis implemented; Phase 1 confirmation **withdrawn** pending unconfounded rerun (`SpuriousSplit` fixed) |
| `EM-004` | `EXP-2026-12-21-001` | Symbolic-to-Neural Cost Asymmetry | Symbolic engine took `0.23 ms`/ep (`Crafter`), `0.03 ms`/ep (`Zendo`) | Hardware latency measurement (`0.166 ms` symbolic vs `73.3 ms` CUDA neural = **`440×`** ratio) |
| `EM-005` | `EXP-2026-12-22-003` | Heavy Radial Tail Under 1D Epps-Pulley SIGReg | `mean_norm = 7.764` and `EP = 0.00773`, yet `std_norm = 6.14`, `p95 = 18.77`, `p99 = 40.27` | **Phase 1-A (`N3`):** radial chi-squared / norm-tail penalty added to SIGReg trainer |
| `EM-006` | `EXP-2026-12-22-003` & `-005` | Global Scalar Conformal Margin Inflation | Sealed `d_cal_quantile = 0.5823` in `[0, 1]^24` (L2 misapplied axis-wise as L_inf) | **Phase 1-A (`N3`):** separate `d_cal_linf_quantile` + single-padded box checks; Mondrian in Phase 2 |
| `EM-007` | `EXP-2026-12-22-008` & `-009` | FiLM Shared-Core Zendo Latent Shrinkage | `M6_s2026` Zendo `id_mse = 0.0326` vs `M2_s2026` `0.3313` (`10.2×` drop), `||z|| = 4.40`, `norm_mse = 0.9765`; one-sided upper hinge (`neural_loss.rs:54-60`) + pooled SIGReg (`neural_train.rs:141-142`) | **Phase 1-B:** compute two-sided SIGReg/variance floor per `domain_id` and gate on `norm_mse` + `wAU` |
| `EM-008` | `EXP-2026-12-22-009` | Ensemble Latent-Rotation Mismatch | Feeding `backend`'s `R^64` vector into `peer.predict_batch_domain` triggered `206,880` (`M2`) / `206,899` (`M6`) stops -> Neural `WT = 0/24`; `NoEnergy` controls received `&[]` (`neural_cli.rs:221-225`) | **Phase 1-B:** shared frozen encoder with `K` predictor heads or canonical output-space disagreement |
| `EM-009` | `EXP-2026-12-22-009` & `-010` | Horizon, Value, CEGAR, Reporting, and Zendo `R-` Masking Bottlenecks | `SP/IP/SH = 0/48`; `A3` `cegar_splits = 0.00` (`C1 != C2` via `core_loop.rs:130`); `A1 == A3`; Zendo `RANDOM = 73/192` vs `A3 = 14–18/192`; `07b D2_ANNEALED` `seed=319` OOD spike (`5.914/ep`); `report.rs` `18` empty-slot Holm inflation | **Phase 1-B:** learned `V(z, subgoal)` critic head, discrete `R-` rule masking inside Zendo CEM, clean `POTENTIAL_DENOISER` / `NO_ENERGY` isolation, and active-only Holm family |
