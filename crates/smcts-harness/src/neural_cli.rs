use crate::config::{AblationConfig, TaskKind};
#[cfg(feature = "neural-burn")]
use crate::harvest::{HarvestOptions, TrajectoryRecord, run_harvest};
use crate::live_emitter::LiveEmitter;
use crate::neural_eval::{NeuralBackend, NeuralPerfCounters, run_neural_episode};
use crate::pilot_live::{
    emit_pilot_episode_spindle, emit_pilot_finish_spindle, emit_pilot_progress,
};
use crate::report::{DEFAULT_N_BOOT, generate_report, write_report_json};
use crate::spindle::{SpindleSink, resolve_spindle_socket};
use crate::telemetry::PilotRecord;
use smcts_jepa::JepaCheckpoint;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
#[cfg(feature = "neural-burn")]
use std::path::Path;
use std::path::PathBuf;
use std::time::Instant;

#[cfg(feature = "neural-burn")]
fn load_samples(path: &Path) -> Result<Vec<smcts_jepa::neural_train::TrainSample>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut out = Vec::new();
    for line in raw.lines().filter(|l| !l.trim().is_empty()) {
        let r: TrajectoryRecord =
            serde_json::from_str(line).map_err(|e| format!("parse {}: {e}", path.display()))?;
        out.push(smcts_jepa::neural_train::TrainSample {
            obs: smcts_jepa::pack_obs_input(&r.obs_features, &r.local_patch),
            action: r.action,
            next_obs: smcts_jepa::pack_obs_input(&r.next_obs_features, &r.next_local_patch),
            reward: r.reward,
            progress: r.progress,
            feasible: r.feasible,
        });
    }
    Ok(out)
}

#[cfg(feature = "neural-burn")]
pub fn cmd_train_jepa(args: &[String]) -> Result<(), String> {
    let mut data_dir = PathBuf::from("/tmp/smcts-p1-data");
    let mut ckpt_out = PathBuf::from("/tmp/smcts-jepa.ckpt.json");
    let mut report_out = PathBuf::from("/tmp/smcts-train-report.json");
    let mut cfg = smcts_jepa::neural_train::NeuralTrainConfig::default();
    let mut harvest_if_missing = false;
    let mut train_seeds = 80usize;
    let mut val_seeds = 16usize;
    let mut cal_seeds = 32usize;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let next_v = |idx: &mut usize| -> Result<String, String> {
            *idx += 1;
            args.get(*idx)
                .cloned()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--data-dir" => data_dir = PathBuf::from(next_v(&mut i)?),
            "--out" => ckpt_out = PathBuf::from(next_v(&mut i)?),
            "--report" => report_out = PathBuf::from(next_v(&mut i)?),
            "--epochs" => cfg.epochs = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--batch-size" => {
                cfg.batch_size = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--hidden" => cfg.hidden_dim = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--lr" => cfg.lr = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--seed" => cfg.seed = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--train-seeds" => train_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--val-seeds" => val_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--cal-seeds" => cal_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--cuda" => cfg.use_cuda = true,
            "--cpu" => cfg.use_cuda = false,
            "--harvest-if-missing" => harvest_if_missing = true,
            other => return Err(format!("unknown flag for train-jepa: {other}")),
        }
        i += 1;
    }

    if harvest_if_missing && !data_dir.join("manifest.json").exists() {
        let _ = run_harvest(&HarvestOptions {
            out_dir: data_dir.clone(),
            train_seeds,
            val_seeds,
            cal_seeds,
            max_steps: 128,
            base_seed: 10_000,
        })?;
    }
    let train = load_samples(&data_dir.join("train.jsonl"))?;
    let val = load_samples(&data_dir.join("val.jsonl"))?;
    let d_cal = load_samples(&data_dir.join("d_cal.jsonl"))?;
    let (ckpt, report) = smcts_jepa::neural_train::train_and_calibrate(&train, &val, &d_cal, &cfg)?;

    if let Some(p) = ckpt_out.parent()
        && !p.as_os_str().is_empty()
    {
        fs::create_dir_all(p).map_err(|e| format!("create dir: {e}"))?;
    }
    fs::write(
        &ckpt_out,
        serde_json::to_string(&ckpt).map_err(|e| format!("serialize ckpt: {e}"))?,
    )
    .map_err(|e| format!("write ckpt: {e}"))?;
    let rjson = serde_json::to_string_pretty(&report).map_err(|e| format!("serialize rep: {e}"))?;
    fs::write(&report_out, &rjson).map_err(|e| format!("write report: {e}"))?;
    println!("{rjson}");
    Ok(())
}

#[cfg(not(feature = "neural-burn"))]
pub fn cmd_train_jepa(_args: &[String]) -> Result<(), String> {
    Err(
        "train-jepa requires building with `--features neural-burn` or `--features neural-cuda`"
            .to_string(),
    )
}

fn summarize_config(recs: &[PilotRecord], cfg: &str, max_budget: u32) -> serde_json::Value {
    let sub: Vec<&PilotRecord> = recs
        .iter()
        .filter(|r| r.config == cfg && r.budget == max_budget)
        .collect();
    let n = sub.len().max(1) as f64;
    let solved = sub.iter().filter(|r| r.solved).count();
    let iron: Vec<&&PilotRecord> = sub.iter().filter(|r| r.task == "IronPickaxe").collect();
    let iron_solved = iron.iter().filter(|r| r.solved).count();
    let mean_ood = sub.iter().map(|r| r.ood_events as f64).sum::<f64>() / n;
    let mean_evals = sub
        .iter()
        .map(|r| r.predictor_step_evals as f64)
        .sum::<f64>()
        / n;
    let mean_splits = sub.iter().map(|r| r.cegar_splits as f64).sum::<f64>() / n;
    let mean_core = sub.iter().map(|r| r.core_clauses as f64).sum::<f64>() / n;
    serde_json::json!({
        "config": cfg,
        "episodes": sub.len(),
        "solve_rate": solved as f64 / n,
        "iron_pickaxe_solve_rate": iron_solved as f64 / iron.len().max(1) as f64,
        "mean_ood_events": mean_ood,
        "mean_predictor_evals": mean_evals,
        "mean_cegar_splits": mean_splits,
        "mean_core_clauses": mean_core,
    })
}

pub fn cmd_neural_pilot(args: &[String]) -> Result<(), String> {
    let mut ckpt_path = PathBuf::from("runs/phase1-ckpt/smcts-jepa.ckpt.json");
    let mut out_dir = PathBuf::from("runs/phase1-neural-pilot");
    let mut live_dir: Option<PathBuf> = None;
    let mut spindle_socket: Option<PathBuf> = None;
    let mut seeds = 6usize;
    let mut max_budget = 256u32;
    let mut use_cuda = false;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let next_v = |idx: &mut usize| -> Result<String, String> {
            *idx += 1;
            args.get(*idx)
                .cloned()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--ckpt" => ckpt_path = PathBuf::from(next_v(&mut i)?),
            "--out" => out_dir = PathBuf::from(next_v(&mut i)?),
            "--live-dir" => live_dir = Some(PathBuf::from(next_v(&mut i)?)),
            "--spindle-socket" => spindle_socket = Some(PathBuf::from(next_v(&mut i)?)),
            "--seeds" => seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--max-budget" => max_budget = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--cuda" => use_cuda = true,
            "--cpu" => use_cuda = false,
            other => return Err(format!("unknown flag for neural-pilot: {other}")),
        }
        i += 1;
    }

    let raw = fs::read_to_string(&ckpt_path)
        .map_err(|e| format!("read ckpt {}: {e}", ckpt_path.display()))?;
    let ckpt: JepaCheckpoint =
        serde_json::from_str(&raw).map_err(|e| format!("parse ckpt: {e}"))?;
    ckpt.validate()?;

    #[cfg(feature = "neural-burn")]
    let burn_rt = if use_cuda {
        Some(smcts_jepa::neural_burn::NeuralBurnRuntime::from_checkpoint(
            &ckpt, true,
        )?)
    } else {
        None
    };
    #[cfg(not(feature = "neural-burn"))]
    if use_cuda {
        return Err("neural-pilot --cuda requires `--features neural-cuda`".to_string());
    }
    let backend = {
        #[cfg(feature = "neural-burn")]
        if let Some(ref rt) = burn_rt {
            NeuralBackend::Burn { ckpt: &ckpt, rt }
        } else {
            NeuralBackend::Cpu(&ckpt)
        }
        #[cfg(not(feature = "neural-burn"))]
        {
            NeuralBackend::Cpu(&ckpt)
        }
    };

    fs::create_dir_all(&out_dir).map_err(|e| format!("create {}: {e}", out_dir.display()))?;
    let mut emitter = match live_dir.as_deref() {
        Some(dir) => Some(LiveEmitter::new(dir)?),
        None => None,
    };
    let resolved_sock = resolve_spindle_socket(spindle_socket.as_deref());
    let mut spindle = SpindleSink::connect(resolved_sock.as_deref());
    let mut perf = NeuralPerfCounters::default();
    let t_all = Instant::now();

    let mut all_recs: Vec<PilotRecord> = Vec::new();
    let tasks = TaskKind::all_tasks();
    let total_runs = tasks.len() * (AblationConfig::ALL.len() + 1) * seeds;
    let mut completed = 0usize;
    let mut solved_total = 0usize;
    let mut cfg_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut recent_events: Vec<String> = Vec::new();

    let f = File::create(out_dir.join("pilot.jsonl")).map_err(|e| format!("create pilot: {e}"))?;
    let mut w = BufWriter::new(f);

    let mut schedule_cfgs: Vec<(AblationConfig, bool)> =
        AblationConfig::ALL.iter().map(|&c| (c, false)).collect();
    schedule_cfgs.push((AblationConfig::D2, true));

    for &task in &tasks {
        for &(cfg, annealed) in &schedule_cfgs {
            for seed in 0..seeds as u64 {
                let recs = run_neural_episode(
                    &backend,
                    task,
                    cfg,
                    annealed,
                    max_budget,
                    seed,
                    &mut perf,
                    emitter.as_mut(),
                )?;
                let mut last_opt: Option<PilotRecord> = None;
                for r in recs {
                    writeln!(
                        w,
                        "{}",
                        serde_json::to_string(&r).map_err(|e| e.to_string())?
                    )
                    .map_err(|e| e.to_string())?;
                    if r.budget == max_budget {
                        completed += 1;
                        if r.solved {
                            solved_total += 1;
                        }
                        let e = cfg_counts.entry(r.config.clone()).or_insert((0, 0));
                        e.0 += 1;
                        if r.solved {
                            e.1 += 1;
                        }
                        last_opt = Some(r.clone());
                    }
                    all_recs.push(r);
                }
                if let Some(ref last) = last_opt {
                    emit_pilot_episode_spindle(&mut spindle, last, completed, solved_total);
                    if let Some(ref mut em) = emitter {
                        emit_pilot_progress(
                            em,
                            last,
                            completed,
                            total_runs,
                            solved_total,
                            &cfg_counts,
                            &mut recent_events,
                        );
                    }
                }
            }
        }
    }
    w.flush().map_err(|e| e.to_string())?;
    let wall_ns = t_all.elapsed().as_nanos() as u64;
    emit_pilot_finish_spindle(
        &mut spindle,
        all_recs.len(),
        solved_total,
        completed,
        seeds,
        max_budget,
        wall_ns,
    );

    let std_recs: Vec<PilotRecord> = all_recs
        .iter()
        .filter(|r| r.config != "D2_ANNEALED")
        .cloned()
        .collect();
    let report = generate_report(&std_recs, DEFAULT_N_BOOT, 0x5EED_B007);
    write_report_json(&out_dir.join("report.json"), &report)?;

    let summary = serde_json::json!({
        "backend": backend.name(),
        "records": all_recs.len(),
        "completed_episodes": completed,
        "solved_episodes": solved_total,
        "wall_ms": wall_ns / 1_000_000,
        "encode_calls": perf.encode_calls,
        "batch_calls": perf.batch_calls,
        "infer_ms": perf.infer_ns / 1_000_000,
        "d_cal_quantile": ckpt.d_cal_quantile,
        "sigreg_stats": ckpt.sigreg_stats,
        "pareto": {
            "D1": summarize_config(&all_recs, "D1", max_budget),
            "D2": summarize_config(&all_recs, "D2", max_budget),
            "D2_ANNEALED": summarize_config(&all_recs, "D2_ANNEALED", max_budget),
            "C1": summarize_config(&all_recs, "C1", max_budget),
            "C2": summarize_config(&all_recs, "C2", max_budget),
        },
        "report_path": out_dir.join("report.json"),
    });
    fs::write(
        out_dir.join("summary.json"),
        serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write summary.json: {e}"))?;
    println!("{summary}");
    Ok(())
}
