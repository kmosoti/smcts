use crate::config::{ControlMode, TaskKind};
use crate::live_emitter::LiveEmitter;
use crate::neural_cli_args::parse_neural_pilot_args;
use crate::neural_crafter::run_neural_crafter_with_diag;
use crate::neural_diag::{CrafterEpisodeDiag, summarize_milestones};
use crate::neural_eval::{NeuralBackend, NeuralPerfCounters, NeuralRunOptions, run_neural_episode};
use crate::neural_schedule::build_neural_schedule;
pub use crate::neural_train_cli::cmd_train_jepa;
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
use std::path::Path;
use std::time::Instant;

fn summarize_config(recs: &[PilotRecord], cfg: &str, max_budget: u32) -> serde_json::Value {
    let sub: Vec<&PilotRecord> = recs
        .iter()
        .filter(|r| r.config == cfg && r.budget == max_budget)
        .collect();
    let n = sub.len().max(1) as f64;
    let solved = sub.iter().filter(|r| r.solved).count();
    let iron: Vec<&&PilotRecord> = sub.iter().filter(|r| r.task == "IronPickaxe").collect();
    let iron_solved = iron.iter().filter(|r| r.solved).count();
    serde_json::json!({
        "config": cfg,
        "episodes": sub.len(),
        "solve_rate": solved as f64 / n,
        "iron_pickaxe_solve_rate": iron_solved as f64 / iron.len().max(1) as f64,
        "mean_ood_events": sub.iter().map(|r| r.ood_events as f64).sum::<f64>() / n,
        "mean_predictor_evals": sub.iter().map(|r| r.predictor_step_evals as f64).sum::<f64>() / n,
        "mean_cegar_splits": sub.iter().map(|r| r.cegar_splits as f64).sum::<f64>() / n,
        "mean_core_clauses": sub.iter().map(|r| r.core_clauses as f64).sum::<f64>() / n,
    })
}

fn load_ckpt(path: &Path) -> Result<JepaCheckpoint, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read ckpt {}: {e}", path.display()))?;
    let ckpt: JepaCheckpoint =
        serde_json::from_str(&raw).map_err(|e| format!("parse ckpt: {e}"))?;
    ckpt.validate()?;
    Ok(ckpt)
}

pub fn cmd_neural_pilot(args: &[String]) -> Result<(), String> {
    let p = parse_neural_pilot_args(args)?;
    if p.seeds > 0 {
        let max_offset = (p.seeds - 1) as u64;
        p.base_seed
            .checked_add(max_offset)
            .ok_or_else(|| format!("seed overflow: {} + {max_offset}", p.base_seed))?;
    }
    let ckpt = load_ckpt(&p.ckpt_path)?;
    let untrained_ckpt = JepaCheckpoint::untrained_seeded(ckpt.arch, 0xCAFE_1A00);
    let peer_ckpts: Vec<JepaCheckpoint> = p
        .ensemble_paths
        .iter()
        .map(|ep| load_ckpt(ep))
        .collect::<Result<_, _>>()?;

    #[cfg(feature = "neural-burn")]
    let burn_rt = if p.use_cuda {
        Some(smcts_jepa::neural_runtime::NeuralBurnRuntime::from_checkpoint(&ckpt, true)?)
    } else {
        None
    };
    #[cfg(feature = "neural-burn")]
    let untrained_rt = if p.use_cuda {
        Some(smcts_jepa::neural_runtime::NeuralBurnRuntime::from_checkpoint(&untrained_ckpt, true)?)
    } else {
        None
    };
    #[cfg(feature = "neural-burn")]
    let peer_rts: Vec<smcts_jepa::neural_runtime::NeuralBurnRuntime> = if p.use_cuda {
        peer_ckpts
            .iter()
            .map(|c| smcts_jepa::neural_runtime::NeuralBurnRuntime::from_checkpoint(c, true))
            .collect::<Result<_, _>>()?
    } else {
        Vec::new()
    };
    #[cfg(not(feature = "neural-burn"))]
    if p.use_cuda {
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
    let untrained_backend = {
        #[cfg(feature = "neural-burn")]
        if let Some(ref rt) = untrained_rt {
            NeuralBackend::Burn {
                ckpt: &untrained_ckpt,
                rt,
            }
        } else {
            NeuralBackend::Cpu(&untrained_ckpt)
        }
        #[cfg(not(feature = "neural-burn"))]
        {
            NeuralBackend::Cpu(&untrained_ckpt)
        }
    };
    let ensemble: Vec<NeuralBackend<'_>> = {
        #[cfg(feature = "neural-burn")]
        if !peer_rts.is_empty() {
            peer_ckpts
                .iter()
                .zip(peer_rts.iter())
                .map(|(c, rt)| NeuralBackend::Burn { ckpt: c, rt })
                .collect()
        } else {
            peer_ckpts.iter().map(NeuralBackend::Cpu).collect()
        }
        #[cfg(not(feature = "neural-burn"))]
        {
            peer_ckpts.iter().map(NeuralBackend::Cpu).collect()
        }
    };

    fs::create_dir_all(&p.out_dir).map_err(|e| format!("create {}: {e}", p.out_dir.display()))?;
    let mut emitter = match p.live_dir.as_deref() {
        Some(dir) => Some(LiveEmitter::new(dir)?),
        None => None,
    };
    let mut spindle =
        SpindleSink::connect(resolve_spindle_socket(p.spindle_socket.as_deref()).as_deref());
    let mut perf = NeuralPerfCounters::default();
    let t_all = Instant::now();

    let base_opts = NeuralRunOptions {
        target_anchor: p.target_anchor,
        denoiser_weight: p.denoiser_weight,
        disagreement_threshold: p.disagreement_threshold,
        cem_horizon: p.cem_horizon,
        potential_shaping: p.potential_shaping,
        exec_mode: p.exec_mode,
        zendo_planner: p.zendo_planner,
        value_weight: p.value_weight,
        policy_weight: p.policy_weight,
        feas_log_weight: p.feas_log_weight,
        planner: p.planner,
        ..NeuralRunOptions::default()
    };
    let schedule = build_neural_schedule(
        base_opts,
        p.include_controls,
        ckpt.denoiser_weight,
        p.denoiser_weight,
        &p.arms,
    )?;

    let tasks = if p.tasks.is_empty() {
        TaskKind::all_tasks()
    } else {
        p.tasks.clone()
    };
    let total_runs = tasks.len() * schedule.len() * p.seeds;
    let (mut completed, mut solved_total) = (0usize, 0usize);
    let mut cfg_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut recent_events: Vec<String> = Vec::new();
    let mut all_recs: Vec<PilotRecord> = Vec::new();
    let mut all_diags: Vec<CrafterEpisodeDiag> = Vec::new();
    let mut w = BufWriter::new(
        File::create(p.out_dir.join("pilot.jsonl")).map_err(|e| format!("create pilot: {e}"))?,
    );
    let mut mw = BufWriter::new(
        File::create(p.out_dir.join("milestones.jsonl"))
            .map_err(|e| format!("create milestones: {e}"))?,
    );

    for &task in &tasks {
        for &(cfg, opts) in &schedule {
            let active = if opts.control_mode == ControlMode::Untrained {
                &untrained_backend
            } else {
                &backend
            };
            let active_ens = if opts.control_mode == ControlMode::Neural {
                ensemble.as_slice()
            } else {
                &[]
            };
            for offset in 0..p.seeds as u64 {
                let seed = p
                    .base_seed
                    .checked_add(offset)
                    .ok_or_else(|| format!("seed overflow: {} + {offset}", p.base_seed))?;
                let (recs, diags) = match task {
                    TaskKind::Crafter(ct) => run_neural_crafter_with_diag(
                        active,
                        active_ens,
                        ct,
                        cfg,
                        opts,
                        p.max_budget,
                        seed,
                        &mut perf,
                        emitter.as_mut(),
                    )?,
                    TaskKind::Zendo(_) => (
                        run_neural_episode(
                            active,
                            active_ens,
                            task,
                            cfg,
                            opts,
                            p.max_budget,
                            seed,
                            &mut perf,
                            emitter.as_mut(),
                        )?,
                        Vec::new(),
                    ),
                };
                for d in diags {
                    if d.budget == p.max_budget {
                        writeln!(
                            mw,
                            "{}",
                            serde_json::to_string(&d).map_err(|e| e.to_string())?
                        )
                        .map_err(|e| e.to_string())?;
                        if spindle.is_active() {
                            spindle.record_metric(
                                "smcts.crafter.milestone",
                                "tier",
                                f64::from(d.highest_milestone),
                                "gauge",
                                false,
                            );
                        }
                    }
                    all_diags.push(d);
                }
                let mut last_opt = None;
                for r in recs {
                    writeln!(
                        w,
                        "{}",
                        serde_json::to_string(&r).map_err(|e| e.to_string())?
                    )
                    .map_err(|e| e.to_string())?;
                    if r.budget == p.max_budget {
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
    mw.flush().map_err(|e| e.to_string())?;
    let wall_ns = t_all.elapsed().as_nanos() as u64;
    emit_pilot_finish_spindle(
        &mut spindle,
        all_recs.len(),
        solved_total,
        completed,
        p.seeds,
        p.max_budget,
        wall_ns,
    );

    // Keep D2_ANNEALED and all control configs inside generate_report (no stripping!).
    let report = generate_report(&all_recs, DEFAULT_N_BOOT, 0x5EED_B007);
    write_report_json(&p.out_dir.join("report.json"), &report)?;

    let summary = serde_json::json!({
        "backend": backend.name(),
        "base_seed": p.base_seed,
        "exec_mode": p.exec_mode.as_str(),
        "zendo_planner": p.zendo_planner.as_str(),
        "value_weight": p.value_weight,
        "policy_weight": p.policy_weight,
        "feas_log_weight": p.feas_log_weight,
        "planner": format!("{:?}", p.planner),
        "spindle_accepted": spindle.stats().accepted,
        "milestones": summarize_milestones(&all_diags, p.max_budget),
        "core_mode": if ckpt.core_mode.is_empty() { "isolated" } else { &ckpt.core_mode },
        "requested_core_mode": p.core_mode.as_str(),
        "unconfounded": true,
        "records": all_recs.len(),
        "completed_episodes": completed,
        "solved_episodes": solved_total,
        "wall_ms": wall_ns / 1_000_000,
        "encode_calls": perf.encode_calls,
        "batch_calls": perf.batch_calls,
        "disagreement_stops": perf.disagreement_stops,
        "infer_ms": perf.infer_ns / 1_000_000,
        "d_cal_quantile": ckpt.d_cal_quantile,
        "d_cal_linf_quantile": ckpt.effective_linf_quantile(),
        "sigreg_stats": ckpt.sigreg_stats,
        "pareto": {
            "D1": summarize_config(&all_recs, "D1", p.max_budget),
            "D2": summarize_config(&all_recs, "D2", p.max_budget),
            "D2_ANNEALED": summarize_config(&all_recs, "D2_ANNEALED", p.max_budget),
            "C1": summarize_config(&all_recs, "C1", p.max_budget),
            "C2": summarize_config(&all_recs, "C2", p.max_budget),
        },
        "report_path": p.out_dir.join("report.json"),
    });
    fs::write(
        p.out_dir.join("summary.json"),
        serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write summary.json: {e}"))?;
    println!("{summary}");
    Ok(())
}
