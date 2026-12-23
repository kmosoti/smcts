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
| `EXP-2026-12-22-010` | `M1A` | 3×`48`-Seed Confirmations (`07a/b/c`, `18,048` eps) | `7377c439` | `g15-01` `RTX 3050 Ti` (`1350 MHz`) | `3,323s` | `$0` / `0 CU` | `passed` | [HF `phase1a-evals`](https://huggingface.co/datasets/kmosoti/smcts-datasets/tree/91a0fd05f4fe8e5e65a9c8ad561eb325a01b6663/phase1a-evals) (`91a0fd05`) · `4,985,520` batch calls · **Errata in `EXP-2026-12-23-011`** |
| `EXP-2026-12-23-011` | `M1A2` | Peer-Review Errata & Protocol Lock (`P1`–`P5`) | `ea39af8785f4` | Local Audit (`fedora-blade`) | `0s` | `$0` / `0 CU` | `inconclusive` | Voided neural Zendo (`3.1`), flagged `0.52%` rollout window starvation (`3.3`), `B0 > A3` on `WoodTable` (`49` vs `28/144`), episode cloning (`113,797` distinct), and locked fresh seeds (`30000..`, `400..447`, `500..547`) |

> **Rebase provenance note (`PR #38`):** Pre-rebase PR commit `7377c439134e` (recorded in immutable `ledger.jsonl` rows `EXP-2026-12-22-006` through `EXP-2026-12-22-010`) landed on `develop` via rebase-merge as `76a716b51156801df9fa78e256c5059b7afe008d`, and withdrawal spec commit `e2647a1c` landed as `3e643f00c5d10c8f0ea57581897d56529b209939`. `xtask ledger-check` resolves this mapping and requires `BASE_REF` ancestry for newly appended rows so future rebase-merges cannot rewrite cited SHAs.

## Preregistered Hypothesis Ledger

> **Phase 1-A.2 peer-review errata (`EXP-2026-12-23-011`):** Independent review of `develop@ea39af8785f4` voided neural Zendo results (`3.1` action-codec mismatch + `consistent_rules()` input), flagged `0.52%` multi-step rollout-window coverage (`3.3`), whole-episode cloning (`113,797` distinct of `255,096`), and mixed look-ahead/scoring settings (`3.6`). Statuses below reflect the corrected peer-review reading pending Phase 1-A.2 reruns on fresh seeds (`400..447`, sealed `500..547`).

| ID | Description | Latest Evidence (`run_id`) | Status | Quantitative Summary (`B = 256` / Corrected Reading) |
|---|---|---|---|---|
| `H0` | `A3` baseline sanity (`eps = 0`) | `EXP-2026-12-21-001` / `-009` / `-010` | `supported` (Phase 0) / **`falsified` (Phase 1 & 1-A)** | `48/48` (`1.0000`) on Phase 0 surrogate; `0.026–0.073` across all Phase 1-A sweeps |
| `H1` / `H1-neural` | `R+` subgoal clamping vs flat CEM (`B0`) | `EXP-2026-12-23-011` | **`untestable` / negative on `WoodTable`** | No neural solves on hard Crafter tasks and Zendo void (`3.1`); on `WoodTable`, `B0` beat `A3` pooled `49` vs `28/144` (`p = 0.009`) |
| `H2` / `H2-neural` | `R^pi` 1-UIP + ChronoBT + PhaseSave (`A3` vs `A1`/`A2`) | `EXP-2026-12-23-011` | **`not supported`** | `2–4%` eval savings occurred mainly in unsolved games via veto step truncation (`96` vs `117` steps); `A1 == A3` across all `384` eps/sweep |
| `H3` / `H3-entangled` | Two-tiered `R-` + Hysteresis CEGAR (`C2` vs `C1`) | `EXP-2026-12-23-011` | **`untested`** | `A3` `mean_cegar_splits = 0.00` across `07a/b/c`; `C1` differed via depth-0 hard blocking (`core_loop.rs:130`) |
| `H4` | Grounded `I5` + conformal padding (`D2` vs `D1`) | `EXP-2026-12-23-011` | `inconclusive` (`D1` harmful) | `D2` beat `D1` on `WoodTable` (`13 vs 2`, `7 vs 0`, `8 vs 0`) but tied `NO_ENERGY` (`13 vs 12`, `7 vs 6`, `8 vs 8`) |
| `N1` | Unconfounded `A3` vs `RANDOM` / `UNTRAINED` / `NO_ENERGY` | `EXP-2026-12-23-011` | **Split: `WoodTable` real / Zendo `void`** | `WoodTable`: `M1 B0 = 25/48`, `M1 A3 = 13/48` vs `UNTRAINED = 0/48`, 1-step random `1/48`; Zendo void (`3.1`) |
| `N2` | Denoiser residual penalty without energy vs `NO_ENERGY` | `EXP-2026-12-22-009` / `-010` | `inconclusive` | `07b`: `+1.04%`, `p_holm = 1.000`; `07c`: `-0.26%`, `p_holm = 1.000` |
| `N3` | Seeded `H=5/10` + radial chi-sq SIGReg + PCA | `EXP-2026-12-23-011` | **`not shown`** | `4,847×` OOD drop came from two Zendo families in `M1`; `M2` sampled `0.52%` of rollout windows; `L_inf` shifted `-0.3%` to `-1.9%` (`+6%` for `M3`); `report.rs:253` mislabeled `POT_DEN vs NO_E` |
| `N4` | Symbolic subgoal target anchors (`current -> terminal -> subgoal`) | `EXP-2026-12-23-011` | `inconclusive` | On `M1 A3`, removing goal target raised `WoodTable` `12 -> 19` (`p = 0.19`) |
| `N5` | Multi-model ensemble disagreement stopping | `EXP-2026-12-23-011` | **`untested`** | Basis rotation mismatch (`EM-008`) plus `max`-over-64 gate (`neural_eval.rs:147`) fired on `100%` of calls even after alignment |
| `N6` | Isolated (`M2`) vs FiLM/SwiGLU (`M6`) shared core | `EXP-2026-12-23-011` | Zendo `void` / Crafter `M6 < M1` | `EM-007` Zendo shrinkage confirmed (`norm_mse = 0.93–0.99` full set); on Crafter at matched `H=5` default, `M6` trailed `M1` (`13 vs 23`, `p = 0.04`) |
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
| `EM-009` | `EXP-2026-12-22-009` / `-011` | Horizon, Value, CEGAR, Reporting, and Zendo Action-Codec Mismatch | Peer review (`EXP-2026-12-23-011`) corrected Zendo root cause from missing `R-` mask to `3.1` train/eval action-codec mismatch (`0/1044` exps; `UNTRAINED + mask = 89/192` vs `M1 + mask = 82/192`). `SP/IP/SH = 0/48`; `A3` `cegar_splits = 0.00`; `B0 > A3` (`49 vs 28/144`); `seed=319` spike confirmed | **Phase 1-A.2:** unified 91-move Zendo codec + hidden counterexamples + pure history features, `>= 95%` random rollout windows, clone-free curriculum harvest, bottom-up symbolic rebuild, hold value critic until fresh-map gates pass |
