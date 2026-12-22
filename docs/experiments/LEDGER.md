# `smcts` Scientific Experiment Ledger

This ledger is the append-only scientific record for `smcts`, pairing the GitHub source repository (`kmosoti/smcts`) with public Hugging Face Hub model/dataset repositories and immutable Google Drive cold archives. Every hypothesis verdict, trained weight checkpoint, dataset shard, hardware telemetry trace, and emergent finding links back to an exact `git_sha`, Hugging Face commit SHA, and SHA-256 content hash.

- **Machine-readable source of truth:** [`docs/experiments/ledger.jsonl`](ledger.jsonl) (strictly append-only; enforced in CI by `cargo xtask ledger-check`).
- **Paired Hugging Face Model Repo:** https://huggingface.co/kmosoti/smcts-jepa (commit `c6d77096eab13f9a1cece41cdcdfe193b8f6aa15`)
- **Paired Hugging Face Dataset Repo:** https://huggingface.co/datasets/kmosoti/smcts-datasets (commit `4cfc6010d86bdfac51f2300bacffa8463c3576c2`)
- **Cold Archive (Google Drive + SQLite Catalog):** `moiric-google-drive:moiric-hub/backups/smcts/` indexed in `~/.local/state/archive-run-data/catalog.sqlite3`

## Paired Repository Topology

| Artifact Class | GitHub (`kmosoti/smcts`) | Hugging Face Hub | Cold Backup (Google Drive) |
|---|---|---|---|
| Source, specs, tests, ledger metadata | Authoritative (`develop` / `main`) | Mirrors `ledger/ledger.jsonl` + Model/Dataset Cards | Included via git SHA provenance |
| Harvested trajectories & sealed `D_cal` | SHA-256 digests only (`ledger.jsonl`) | `datasets/kmosoti/smcts-datasets` (`phase1-trajectories/`) | Manifest archived (`EXP-2026-12-22-005.tar.zst`) |
| Trained Burn `0.22.1` SIGReg checkpoints | SHA-256 digests only (`ledger.jsonl`) | `kmosoti/smcts-jepa` (`phase1/EXP-2026-12-22-003/`) | Sealed `.tar.zst` (`1rmM1y6dTVZryJ4l-8lz5ziCMGLhII0Hy`) |
| Pilot JSONLs, CIs, `g15-01` GPU telemetry | SHA-256 digests + summary docs | `datasets/kmosoti/smcts-datasets` (`phase0-pilot/`, `phase1-neural-pilot/`) | Sealed `.tar.zst` (`EXP-2026-12-21-001` & `-005`) |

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
| `EXP-2026-12-22-005` | `M1` | Live Neural Ablations (`480` eps / `1,440` recs) | `41820104` | `g15-01` `RTX 3050 Ti` (`1350 MHz`) | `37.4s` | `$0` / `0 CU` | `passed` | [HF `phase1-neural-pilot`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/4cfc6010d86bdfac51f2300bacffa8463c3576c2/phase1-neural-pilot) · [HF model receipt](https://huggingface.co/kmosoti/smcts-jepa/tree/c6d77096eab13f9a1cece41cdcdfe193b8f6aa15/phase1/EXP-2026-12-22-005) · Drive `1rmM1y6d...` (`e7af08d1...`) · **Errata:** Hypothesis verdicts withdrawn in Phase 1-A pending unconfounded reruns (`N1`–`N6`); `H0 = falsified` (`0.6875`) |

## Preregistered Hypothesis Ledger

> **Phase 1-A audit status:** All Phase 1 neural hypothesis verdicts from `EXP-2026-12-22-005` are **withdrawn pending unconfounded Phase 1-A reruns (`N1`–`N6`)**; see [`phase1-neural-summary.md`](phase1-neural-summary.md) and [`hypotheses.md`](hypotheses.md).

| ID | Description | Latest Evidence (`run_id`) | Status | Quantitative Summary (`B = 256` / All Rungs) |
|---|---|---|---|---|
| `H0` | `A3` baseline sanity (`eps = 0`) | `EXP-2026-12-21-001` / `-005` | `supported` (Phase 0) / **`falsified` (Phase 1)** | `48/48` (`1.0000`) on Phase 0 surrogate; `33/48` (`0.6875`) on `0.66M` Phase 1 neural JEPA |
| `H1` / `H1-neural` | `R+` subgoal clamping vs flat CEM (`B0`) | `EXP-2026-12-22-005` | Phase 1 verdict **withdrawn** (rerun `N1`) | Surrogate `+84.3 pp`; raw confounded Phase 1 `+68.75 pp` (`[+56.25, +81.25]`), `-60.2%` GPU evals |
| `H2` / `H2-neural` | `R^pi` 1-UIP + ChronoBT + PhaseSave (`A3` vs `A1`/`A2`) | `EXP-2026-12-22-005` | Phase 1 verdict **withdrawn** (rerun `N1`) | Raw confounded Phase 1 `A3` `-2,434.7` evals vs `A1`, `-2,221.0` vs `A2` (used synthetic CEM multipliers) |
| `H3` / `H3-entangled` | Two-tiered `R-` + Hysteresis CEGAR (`C2` vs `C1`) | `EXP-2026-12-22-005` | Phase 1 verdict **withdrawn** (`C2 == A3`) | Raw solve diff `0.00 pp`, evals `+1,486`; `C1` is `cegar_d_max = 0` with `TwoTiered` `R-` |
| `H4` | Grounded SIGReg + conformal padding (`D2` vs `D1`) | `EXP-2026-12-22-005` | Phase 1 verdict **withdrawn** (`D2 == A3`) | Raw confounded `D2` vs `D1` used asymmetric `p99` vs `p95` norm caps and double conformal padding |
| `H4-pareto` | Budget-annealed conformal + local prior blend (`D2_ANNEALED`) | `EXP-2026-12-22-005` | Phase 1 verdict **withdrawn** (rerun `N1`/`N4`) | Stripped from Phase 1 `generate_report`; raw `72.92%` solve at `51.38` OOD pending unconfounded rerun |
| `G11` | Real sealed `D_cal` split-conformal quantile | `EXP-2026-12-22-003` | `passed` (2D L2/L_inf audit pending `N3`) | `d_cal_quantile = 0.5823` (L2, previously applied axis-wise as L_inf) across `12,477` transitions |
| `G12` | Real SIGReg isotropic Gaussian manifold geometry | `EXP-2026-12-22-003` | `passed` (with tail finding) | `mean_norm = 7.764` (target `7.97`), `EP = 0.00773`, heavy tail `p99 = 40.27` (`EM-005`) |

## Emergence & Anomaly Log

| ID | Discovered In | Phenomenon | Quantitative Evidence | Architectural Follow-Up |
|---|---|---|---|---|
| `EM-001` | `EXP-2026-12-21-001` | `A2` Non-Chrono Compute Inversion | At `eps=0.10`, `A2` burned `1,334` evals (`+37%` worse than `B1`); `A3` ChronoBT+PhaseSave flipped to `831` (`-37.7%`) | Phase 1 neural confirmation **withdrawn** pending unconfounded `N1` rerun (CEM multipliers removed) |
| `EM-002` | `EXP-2026-12-21-001` | `H4` Safety-vs-Completability Pareto Frontier | Fixed conformal `D2` dropped `IronPickaxe` solve rate (`55.6% -> 40.3%`) while cutting OOD `3.9×` | Phase 1 `D2_ANNEALED` lift **withdrawn** pending unconfounded `N1`/`N4` rerun (`p99` unified, single pad) |
| `EM-003` | `EXP-2026-12-21-001` | `H3` Eager CEGAR Fragmentation | Splitting on `1` pos + `1` neg witness doubled `R-_core` (`3.95 -> 6.73`) and spiked OOD (`0.33 -> 1.50`) | Hysteresis implemented; Phase 1 confirmation **withdrawn** pending unconfounded rerun (`SpuriousSplit` fixed) |
| `EM-004` | `EXP-2026-12-21-001` | Symbolic-to-Neural Cost Asymmetry | Symbolic engine took `0.23 ms`/ep (`Crafter`), `0.03 ms`/ep (`Zendo`) | Hardware latency measurement (`0.166 ms` symbolic vs `73.3 ms` CUDA neural = **`440×`** ratio) |
| `EM-005` | `EXP-2026-12-22-003` | Heavy Radial Tail Under 1D Epps-Pulley SIGReg | `mean_norm = 7.764` and `EP = 0.00773`, yet `std_norm = 6.14`, `p95 = 18.77`, `p99 = 40.27` | **Phase 1-A (`N3`):** radial chi-squared / norm-tail penalty added to SIGReg trainer |
| `EM-006` | `EXP-2026-12-22-003` & `-005` | Global Scalar Conformal Margin Inflation | Sealed `d_cal_quantile = 0.5823` in `[0, 1]^24` (L2 misapplied axis-wise as L_inf) | **Phase 1-A (`N3`):** separate `d_cal_linf_quantile` + single-padded box checks; Mondrian in Phase 2 |
