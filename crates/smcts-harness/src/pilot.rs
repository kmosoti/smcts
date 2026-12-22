use crate::a2ui::bootstrap_frame;
use crate::config::{AblationConfig, EPSILON_LEVELS, RunSpec, TaskKind};
use crate::crafter_runner::run_crafter_ladder_live;
use crate::live_emitter::LiveEmitter;
use crate::telemetry::{PilotRecord, write_jsonl};
use crate::zendo_runner::run_zendo_ladder_live;
use serde::{Deserialize, Serialize};
use smcts_jepa::EpsilonLevel;
use std::collections::BTreeMap;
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
    let mut emitter = match live_dir {
        Some(dir) => Some(LiveEmitter::new(dir)?),
        None => None,
    };
    let ladder = run_single_ladder_live(
        spec.task,
        spec.config,
        spec.epsilon,
        spec.budget,
        spec.seed,
        emitter.as_mut(),
        step_delay_ms,
    )?;
    ladder
        .into_iter()
        .last()
        .ok_or_else(|| "empty ladder output".to_string())
}

pub fn run_pilot(opts: &PilotOptions) -> Result<PilotSummary, String> {
    run_pilot_live(opts, None)
}

pub fn run_pilot_live(
    opts: &PilotOptions,
    live_dir: Option<&Path>,
) -> Result<PilotSummary, String> {
    let seeds = opts.seeds.max(1);
    let mut crafter_records = Vec::new();
    let mut zendo_records = Vec::new();
    let mut emitter = match live_dir {
        Some(dir) => Some(LiveEmitter::new(dir)?),
        None => None,
    };
    let total_runs =
        TaskKind::all_tasks().len() * AblationConfig::ALL.len() * EPSILON_LEVELS.len() * seeds;
    let mut completed = 0usize;
    let mut solved_total = 0usize;
    let mut cfg_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut recent_events = Vec::new();

    for task in TaskKind::all_tasks() {
        for config in AblationConfig::ALL {
            for epsilon in EPSILON_LEVELS {
                for seed in 0..(seeds as u64) {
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
                            frame.data_model.pilot_stream.current_label = label.clone();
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
                    match task {
                        TaskKind::Crafter(_) => crafter_records.extend(recs),
                        TaskKind::Zendo(_) => zendo_records.extend(recs),
                    }
                }
            }
        }
    }

    let crafter_path = opts.out_dir.join("pilot_crafter.jsonl");
    let zendo_path = opts.out_dir.join("pilot_zendo.jsonl");
    write_jsonl(&crafter_path, &crafter_records)?;
    write_jsonl(&zendo_path, &zendo_records)?;

    Ok(PilotSummary {
        records_written: crafter_records.len() + zendo_records.len(),
        crafter_file: crafter_path.display().to_string(),
        zendo_file: zendo_path.display().to_string(),
    })
}
