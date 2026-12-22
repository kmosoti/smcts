use crate::a2ui::bootstrap_frame;
use crate::config::{AblationConfig, BUDGET_LADDER, EPSILON_LEVELS, RunSpec, TaskKind};
use crate::crafter_runner::run_crafter_ladder_live;
use crate::live_emitter::LiveEmitter;
use crate::spindle::{SpindleSink, resolve_spindle_socket};
use crate::telemetry::{PilotRecord, ResumeKey, load_valid_jsonl_for_resume, record_resume_key};
use crate::zendo_runner::run_zendo_ladder_live;
use serde::{Deserialize, Serialize};
use smcts_jepa::EpsilonLevel;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct PilotOptions {
    pub out_dir: PathBuf,
    pub seeds: usize,
    pub max_budget: u32,
}

impl Default for PilotOptions {
    fn default() -> Self {
        Self {
            out_dir: PathBuf::from("runs"),
            seeds: 6,
            max_budget: 256,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PilotSummary {
    pub records_written: usize,
    pub crafter_file: String,
    pub zendo_file: String,
}

pub fn run_single_ladder_live(
    task: TaskKind,
    config: AblationConfig,
    epsilon: EpsilonLevel,
    max_budget: u32,
    seed: u64,
    emitter: Option<&mut LiveEmitter>,
    step_delay_ms: u64,
) -> Result<Vec<PilotRecord>, String> {
    match task {
        TaskKind::Crafter(ct) => run_crafter_ladder_live(
            ct,
            config,
            epsilon,
            max_budget,
            seed,
            emitter,
            step_delay_ms,
        ),
        TaskKind::Zendo(zf) => run_zendo_ladder_live(
            zf,
            config,
            epsilon,
            max_budget,
            seed,
            emitter,
            step_delay_ms,
        ),
    }
}

pub fn run_single_ladder(
    task: TaskKind,
    config: AblationConfig,
    epsilon: EpsilonLevel,
    max_budget: u32,
    seed: u64,
) -> Result<Vec<PilotRecord>, String> {
    run_single_ladder_live(task, config, epsilon, max_budget, seed, None, 0)
}

pub fn run_single(spec: RunSpec) -> Result<PilotRecord, String> {
    run_single_live(spec, None, 0)
}

pub fn run_single_live(
    spec: RunSpec,
    live_dir: Option<&Path>,
    step_delay_ms: u64,
) -> Result<PilotRecord, String> {
    run_single_with_spindle(spec, live_dir, step_delay_ms, None)
}

pub fn run_single_with_spindle(
    spec: RunSpec,
    live_dir: Option<&Path>,
    step_delay_ms: u64,
    spindle_socket: Option<&Path>,
) -> Result<PilotRecord, String> {
    let mut emitter = match live_dir {
        Some(dir) => Some(LiveEmitter::new(dir)?),
        None => None,
    };
    let sock = resolve_spindle_socket(spindle_socket);
    let mut spindle = SpindleSink::connect(sock.as_deref());
    let ladder = run_single_ladder_live(
        spec.task,
        spec.config,
        spec.epsilon,
        spec.budget,
        spec.seed,
        emitter.as_mut(),
        step_delay_ms,
    )?;
    let rec = ladder
        .into_iter()
        .last()
        .ok_or_else(|| "empty ladder output".to_string())?;
    if spindle.is_active() {
        let val = serde_json::to_value(&rec).unwrap_or_default();
        spindle.record_json_log("smcts-harness", "info", val.clone());
        spindle.record_agent_run(
            &format!("{}-{}-{}", rec.env, rec.task, rec.seed),
            if rec.solved { "solved" } else { "unsolved" },
            val,
        );
        spindle.finish();
    }
    Ok(rec)
}

pub fn run_pilot(opts: &PilotOptions) -> Result<PilotSummary, String> {
    run_pilot_with_options(opts, None, false, None)
}

pub fn run_pilot_live(
    opts: &PilotOptions,
    live_dir: Option<&Path>,
) -> Result<PilotSummary, String> {
    run_pilot_with_options(opts, live_dir, false, None)
}

pub fn run_pilot_with_options(
    opts: &PilotOptions,
    live_dir: Option<&Path>,
    resume: bool,
    spindle_socket: Option<&Path>,
) -> Result<PilotSummary, String> {
    let seeds = opts.seeds.max(1);
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("create out dir {}: {e}", opts.out_dir.display()))?;
    let pilot_path = opts.out_dir.join("pilot.jsonl");

    let expected_rungs: Vec<u32> = {
        let mut r: Vec<u32> = BUDGET_LADDER
            .iter()
            .copied()
            .filter(|&b| b <= opts.max_budget)
            .collect();
        if r.is_empty() {
            r.push(opts.max_budget);
        }
        r
    };
    let final_rung = *expected_rungs.last().unwrap_or(&opts.max_budget);

    let mut completed_keys: BTreeSet<ResumeKey> = BTreeSet::new();
    let mut cfg_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut solved_total = 0usize;
    let mut completed = 0usize;
    let mut total_records = 0usize;

    if resume {
        let existing = load_valid_jsonl_for_resume(&pilot_path)?;
        total_records = existing.len();
        for rec in &existing {
            completed_keys.insert(record_resume_key(rec));
            if rec.budget == final_rung {
                completed += 1;
                if rec.solved {
                    solved_total += 1;
                }
                let entry = cfg_counts.entry(rec.config.clone()).or_insert((0, 0));
                entry.0 += 1;
                if rec.solved {
                    entry.1 += 1;
                }
            }
        }
    }

    let file = if resume {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&pilot_path)
            .map_err(|e| format!("open append {}: {e}", pilot_path.display()))?
    } else {
        File::create(&pilot_path).map_err(|e| format!("create {}: {e}", pilot_path.display()))?
    };
    let mut writer = BufWriter::new(file);

    let mut emitter = match live_dir {
        Some(dir) => Some(LiveEmitter::new(dir)?),
        None => None,
    };
    let sock = resolve_spindle_socket(spindle_socket);
    let mut spindle = SpindleSink::connect(sock.as_deref());
    let total_runs =
        TaskKind::all_tasks().len() * AblationConfig::ALL.len() * EPSILON_LEVELS.len() * seeds;
    let mut recent_events = Vec::new();

    if spindle.is_active() {
        let evt = if resume {
            "pilot_resume"
        } else {
            "pilot_start"
        };
        spindle.record_event(
            evt,
            serde_json::json!({
                "total_episodes": total_runs,
                "resumed_episodes": completed,
                "existing_records": total_records,
            }),
        );
    }

    for task in TaskKind::all_tasks() {
        for config in AblationConfig::ALL {
            for epsilon in EPSILON_LEVELS {
                for seed in 0..(seeds as u64) {
                    let all_present = expected_rungs.iter().all(|&b| {
                        completed_keys.contains(&(
                            task.env().as_str().to_string(),
                            task.as_str().to_string(),
                            seed,
                            epsilon.basis_points(),
                            config.as_str().to_string(),
                            b,
                        ))
                    });
                    if all_present {
                        continue;
                    }

                    let emit_episode = emitter.as_mut().filter(|_| completed.is_multiple_of(8));
                    let recs = run_single_ladder_live(
                        task,
                        config,
                        epsilon,
                        opts.max_budget,
                        seed,
                        emit_episode,
                        0,
                    )?;
                    for rec in &recs {
                        let key = record_resume_key(rec);
                        if completed_keys.insert(key) {
                            let line = serde_json::to_string(rec)
                                .map_err(|e| format!("serialize record: {e}"))?;
                            writeln!(writer, "{line}")
                                .map_err(|e| format!("write {}: {e}", pilot_path.display()))?;
                            total_records += 1;
                        }
                    }
                    writer
                        .flush()
                        .map_err(|e| format!("flush {}: {e}", pilot_path.display()))?;

                    completed += 1;
                    if let Some(last) = recs.last() {
                        if last.solved {
                            solved_total += 1;
                        }
                        let entry = cfg_counts.entry(last.config.clone()).or_insert((0, 0));
                        entry.0 += 1;
                        if last.solved {
                            entry.1 += 1;
                        }
                        if spindle.is_active() {
                            spindle.record_json_log(
                                "smcts-pilot",
                                "info",
                                serde_json::to_value(last).unwrap_or_default(),
                            );
                        }
                        if let Some(em) = emitter.as_mut() {
                            let label = format!(
                                "{}/{} {} eps={} seed={} solved={}",
                                last.env,
                                last.task,
                                last.config,
                                last.epsilon,
                                last.seed,
                                last.solved
                            );
                            recent_events.push(label.clone());
                            if recent_events.len() > 24 {
                                recent_events.remove(0);
                            }
                            let mut frame = bootstrap_frame();
                            frame.data_model.pilot_stream.completed_runs = completed;
                            frame.data_model.pilot_stream.total_runs = total_runs;
                            frame.data_model.pilot_stream.current_label = label;
                            frame.data_model.pilot_stream.current_config = last.config.clone();
                            frame.data_model.pilot_stream.current_epsilon = last.epsilon;
                            frame.data_model.pilot_stream.solved_count = solved_total;
                            frame.data_model.pilot_stream.solve_rate_by_config = cfg_counts
                                .iter()
                                .map(|(k, &(n, ok))| (k.clone(), ok as f64 / n.max(1) as f64))
                                .collect();
                            frame.data_model.pilot_stream.recent_events = recent_events.clone();
                            let _ = em.emit_frame(
                                "pilot_progress",
                                &mut frame,
                                serde_json::json!({"completed": completed, "total": total_runs, "last": last}),
                            );
                            if let Ok(line) = serde_json::to_string(last) {
                                println!("{line}");
                            }
                        }
                    }
                }
            }
        }
    }

    if spindle.is_active() {
        spindle.record_agent_run(
            "pilot",
            "completed",
            serde_json::json!({"records_written": total_records, "solved_episodes": solved_total}),
        );
        spindle.finish();
    }

    let p_str = pilot_path.display().to_string();
    Ok(PilotSummary {
        records_written: total_records,
        crafter_file: p_str.clone(),
        zendo_file: p_str,
    })
}
