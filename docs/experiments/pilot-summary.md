# Phase 0 Pilot Results

This report records the verified Phase 0 soak, oracle, throughput, and pilot results executed on an ephemeral CPU-only GCP Spot VM.

## Execution Environment and Orphan Audit

All heavy compilation, `PROPTEST_CASES=10000` property soaks, and the pilot sweep ran off-workstation on GCP Spot so local laptops remained free and zero Phase 1 Colab GPU units were spent.

- **Spot VM hardware.** `smcts-p0-gate1-r3` (`c3d-standard-16-lssd` Spot, `16` vCPU, `64 GiB` RAM) in `us-central1-a` (`IPV6_ONLY` on `green-infra-ipv6-only`, `ubuntu-2404-noble-amd64-v20261217`), burning `0` Colab GPU Compute Units.
- **Duration and budget.** `243` seconds wall time (`start_epoch=1797903708`, `end_epoch=1797903951`, `exit_code=0`, `preempted=false`), with Spot cost `~$0.0136` (`$0.202/hr` class, inside the `$1.33/day` `nomos-ctl` ledger cap and `$30` Phase 0 ceiling).
- **Post-teardown orphan check.** Deleting `smcts-p0-gate1-r3` left `0` `smcts-*` or `offload-*` instances and `0` orphaned disks in project `moiric` (only `nomos-hub-01` remained).

## Gate Verification and Single-Core Throughput

Every verification gate ran against `m0/06-live-a2ui-watch` (`6234fc3c9dae4b29d72d769d577812680af3b837`, rebased stack on `m0/05-gcp-pilot-and-readiness`) with `BASE_REF=44dcc3f349ec648adddfabc16fbfd57ed163fe53`:

- **Workspace checks (`cargo xtask verify`).** Passed formatting, `cargo check --workspace --locked`, `clippy -D warnings`, all unit and integration tests (`pilot_resume_and_spindle` `3/3`, `spindle_wire_and_mirror` `5/5`, `watch_server` `5/5`), architecture DAG and `<= 350` LOC checks (`6` crates), and trust-boundary separation (`27` commits checked on `m0/05-gcp-pilot-and-readiness`).
- **Deep soak (`PROPTEST_CASES=10000 cargo xtask soak`).** Passed across all five crates, including `trybuild` `NegativeCore` write isolation (`1/1`), `varisat` soundness checks (`3/3`, `0` unsound or budget-tainted core clauses), frame oracles (`1/1`), and chronological CDCL invariants (`4/4`).
- **Crafter release oracle.** `cargo test --release -p smcts-verifier --test crafter_oracle` passed (`7/7` in `0.05s`, including `100,000` steps above the `50,000 steps/s` threshold).
- **Pilot execution and genuine mid-ladder `--resume`.** Phase 1 (`smcts pilot --out runs/ --live-dir runs/live --seeds 6 --max-budget 64`) wrote `1,728` records in `4.75s`; Phase 2 (`smcts pilot --out runs/ --live-dir runs/live --seeds 6 --resume`) resumed and completed all `5,184` JSONL records (`8` tasks by `9` configs by `4` epsilons by `6` seeds by `3` budgets) in `8.83s`. `runs/pilot.jsonl` and `runs/live/pilot.jsonl` are byte-identical (`5,184` lines, `1,318,842` B), alongside `8,902` live telemetry events (`seq=5126`) and `runs/live/surface.json` preserving real final episode state (`ZendoBoard`, `ParityAndColor`, `stage=3`, `energy_norm=-0.10795673`) with `PilotStream` (`1728/1728`, `solved_count=1464`).

## Hypothesis Outcomes (`N_boot = 2000`)

`smcts report` evaluated `H0` through `H4` across all `5,184` pilot records using `2,000` paired bootstrap resamples:

| Epsilon | Hypothesis | Comparison | Primary Metric | Pairs | Mean [95% Bootstrap CI] | Status | Secondary Notes |
|---:|---|---|---|---:|---|---|---|
| `0.0` | `H0` | `A3 sanity @ budget=256` | `solve_rate` | 48 | `1.0000 [1.0000, 1.0000]` | `supported` | `48/48` baseline tasks solved |
| `0.0` | `H1` | `B1 vs B0` | `delta_solve` | 108 | `0.8426 [0.7685, 0.9074]` | `supported` | `delta_eval_saved = +1722.0 [1360.4, 2097.8]` |
| `0.0` | `H1` | `A3 vs B0` | `delta_solve` | 108 | `0.8426 [0.7685, 0.9074]` | `supported` | `delta_eval_saved = +1722.0 [1369.8, 2086.9]` |
| `0.0` | `H2` | `A3 vs A1` | `composite_solve_and_eval_saved` | 144 | `0.0728 [0.0331, 0.1192]` | `supported` | `delta_eval_saved = +44.0 [20.5, 72.5]` |
| `0.0` | `H2` | `A3 vs A2` | `composite_solve_and_eval_saved` | 144 | `0.0000 [0.0000, 0.0000]` | `inconclusive` | Zero conflict divergence at `epsilon = 0` |
| `0.0` | `H3` | `C2 vs C1` | `delta_solve` | 144 | `0.0000 [0.0000, 0.0000]` | `inconclusive` | `delta_eval_saved = 0.0` |
| `0.0` | `H4` | `D2 vs D1` | `delta_ood_saved` | 144 | `0.7986 [0.6042, 1.0000]` | `supported` | `delta_solve = 0.0 [0.0, 0.0]` |
| `0.01` | `H1` | `B1 vs B0` | `delta_solve` | 108 | `0.8148 [0.7407, 0.8796]` | `supported` | `delta_eval_saved = +1571.6 [1245.3, 1908.0]` |
| `0.01` | `H1` | `A3 vs B0` | `delta_solve` | 108 | `0.7963 [0.7222, 0.8704]` | `supported` | `delta_eval_saved = +1625.3 [1300.1, 1987.9]` |
| `0.01` | `H2` | `A3 vs A1` | `composite_solve_and_eval_saved` | 144 | `0.1329 [0.0270, 0.2566]` | `supported` | `delta_eval_saved = +104.2 [35.5, 190.5]` |
| `0.01` | `H2` | `A3 vs A2` | `composite_solve_and_eval_saved` | 144 | `0.2199 [0.1716, 0.2779]` | `supported` | `delta_eval_saved = +180.7 [142.1, 231.3]` |
| `0.01` | `H3` | `C2 vs C1` | `delta_solve` | 144 | `0.0000 [0.0000, 0.0000]` | `inconclusive` | `delta_eval_saved = -53.5 [-104.7, -21.5]` |
| `0.01` | `H4` | `D2 vs D1` | `delta_ood_saved` | 144 | `1.6250 [0.8611, 2.5417]` | `supported` | `delta_solve = -0.0278 [-0.0556, -0.0069]` |
| `0.03` | `H1` | `B1 vs B0` | `delta_solve` | 108 | `0.7130 [0.6296, 0.7963]` | `supported` | `delta_eval_saved = +1300.7 [1008.7, 1632.7]` |
| `0.03` | `H1` | `A3 vs B0` | `delta_solve` | 108 | `0.7037 [0.6204, 0.7870]` | `supported` | `delta_eval_saved = +1434.7 [1149.3, 1754.3]` |
| `0.03` | `H2` | `A3 vs A1` | `composite_solve_and_eval_saved` | 144 | `0.2571 [0.1284, 0.3977]` | `supported` | `delta_eval_saved = +259.7 [134.8, 403.5]` |
| `0.03` | `H2` | `A3 vs A2` | `composite_solve_and_eval_saved` | 144 | `0.3165 [0.2450, 0.3968]` | `supported` | `delta_eval_saved = +360.3 [277.9, 453.8]` |
| `0.03` | `H3` | `C2 vs C1` | `delta_solve` | 144 | `-0.0069 [-0.0208, 0.0000]` | `inconclusive` | `delta_eval_saved = -182.7 [-300.5, -88.5]` |
| `0.03` | `H4` | `D2 vs D1` | `delta_ood_saved` | 144 | `1.8472 [0.4931, 3.2153]` | `supported` | `delta_solve = -0.0694 [-0.1181, -0.0208]` |
| `0.1` | `H1` | `B1 vs B0` | `delta_solve` | 108 | `0.6944 [0.6111, 0.7778]` | `supported` | `delta_eval_saved = +1210.0 [930.2, 1520.9]` |
| `0.1` | `H1` | `A3 vs B0` | `delta_solve` | 108 | `0.6389 [0.5463, 0.7315]` | `supported` | `delta_eval_saved = +1369.1 [1097.5, 1657.7]` |
| `0.1` | `H2` | `A3 vs A1` | `composite_solve_and_eval_saved` | 144 | `0.2611 [0.1444, 0.3881]` | `supported` | `delta_eval_saved = +304.3 [170.5, 459.3]` |
| `0.1` | `H2` | `A3 vs A2` | `composite_solve_and_eval_saved` | 144 | `0.3771 [0.3027, 0.4691]` | `supported` | `delta_eval_saved = +503.0 [400.8, 610.4]` |
| `0.1` | `H3` | `C2 vs C1` | `delta_solve` | 144 | `-0.0208 [-0.0486, 0.0000]` | `inconclusive` | `delta_eval_saved = -206.0 [-326.7, -105.8]` |
| `0.1` | `H4` | `D2 vs D1` | `delta_ood_saved` | 144 | `1.5417 [0.5556, 2.5486]` | `supported` | `delta_solve = -0.1181 [-0.1806, -0.0625]` |

## Honest Interpretation of Divergences

- **`H0` and `H1` (`supported`).** `R+` subgoal clamping raised solve rates by `+63.9%` to `+84.3%` across every `epsilon` level while saving `+1,210` to `+1,722` surrogate evaluations per episode.
- **`H2` (`supported` under nonzero error).** Two-tiered `R-` (`A3 vs A1`) saved evaluations across all four `epsilon` levels. `ChronoBT` with `PhaseSaving` (`A3 vs A2`) matched `A2` at `epsilon = 0` where no conflicts fired, and saved `+180.7` to `+503.0` evaluations at nonzero `epsilon`.
- **`H3` (`inconclusive`).** `C2` (`D_max = 4`) vs. `C1` (`D_max = 0`) showed `delta_solve` 95% CIs containing `0.0` across all four `epsilon` levels (`0.0000` at `epsilon <= 0.01`, `-0.0069` at `0.03`, `-0.0208` at `0.1`), and spent more surrogate evaluations (`-53.5` to `-206.0` saved) on extra refinement iterations. Phase 0 testbeds did not produce enough spurious continuous cell collisions to reward CEGAR splitting over `D_max = 0`.
- **`H4` (`supported` on `delta_ood_saved`, trade-off on `delta_solve`).** Grounded `I5` energy plus conformal quantile widening prevented `+0.80` to `+1.85` OOD events per episode across all `epsilon` levels, while tightening safety margins reduced `delta_solve` by `-2.78%` to `-11.81%` at nonzero `epsilon`.
