use crate::a2ui::PilotStreamModel;
use crate::config::{AblationConfig, BUDGET_LADDER, EPSILON_LEVELS, RunSpec, TaskKind};
use crate::crafter_runner::run_crafter_ladder_live;
use crate::live_emitter::LiveEmitter;
use crate::pilot_live::{
    emit_pilot_episode_spindle, emit_pilot_finish_spindle, emit_pilot_progress,
    emit_single_spindle, emit_single_spindle_error, load_resumed_state, open_mirrored_writer,
    solve_rates,
};
use crate::spindle::{SpindleSink, resolve_spindle_socket};
use crate::telemetry::{PilotRecord, record_resume_key};
use crate::zendo_runner::run_zendo_ladder_live;
use serde::{Deserialize, Serialize};
use smcts_jepa::EpsilonLevel;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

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
    let run_id = format!(
        "{}-{}-{}",
        spec.task.env().as_str(),
        spec.task.as_str(),
        spec.seed
    );
    let t0 = Instant::now();
    let ladder = match run_single_ladder_live(
        spec.task,
        spec.config,
        spec.epsilon,
        spec.budget,
        spec.seed,
        emitter.as_mut(),
        step_delay_ms,
    ) {
        Ok(l) => l,
        Err(e) => {
            let duration_ns = t0.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
            emit_single_spindle_error(&mut spindle, &run_id, duration_ns);
            return Err(e);
        }
    };
    let duration_ns = t0.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
    let rec = ladder
        .into_iter()
        .last()
        .ok_or_else(|| "empty ladder output".to_string())?;
    emit_single_spindle(&mut spindle, &rec, duration_ns);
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
    let pilot_start = Instant::now();
    let seeds = opts.seeds.max(1);
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("create out dir {}: {e}", opts.out_dir.display()))?;
    let pilot_path = opts.out_dir.join("pilot.jsonl");

    let mut expected_rungs: Vec<u32> = BUDGET_LADDER
        .iter()
        .copied()
        .filter(|&b| b <= opts.max_budget)
        .collect();
    if expected_rungs.is_empty() {
        expected_rungs.push(opts.max_budget);
    }
    let final_rung = *expected_rungs.last().unwrap_or(&opts.max_budget);

    let mut state = load_resumed_state(&pilot_path, resume, final_rung)?;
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
    let mut mirror_writer = open_mirrored_writer(live_dir, &opts.out_dir, resume, &state.existing)?;

    let mut emitter = match live_dir {
        Some(dir) => Some(LiveEmitter::new(dir)?),
        None => None,
    };
    let total_runs =
        TaskKind::phase0_tasks().len() * AblationConfig::ALL.len() * EPSILON_LEVELS.len() * seeds;
    if let Some(em) = emitter.as_mut() {
        em.set_pilot_overlay(Some(PilotStreamModel {
            completed_runs: state.completed,
            total_runs,
            current_label: if resume {
                "resuming pilot".to_string()
            } else {
                "starting pilot".to_string()
            },
            current_config: "A3".to_string(),
            current_epsilon: 0.0,
            solved_count: state.solved_total,
            solve_rate_by_config: solve_rates(&state.cfg_counts),
            recent_events: Vec::new(),
        }));
    }

    let sock = resolve_spindle_socket(spindle_socket);
    let mut spindle = SpindleSink::connect(sock.as_deref());
    let mut recent_events = Vec::new();
    let mut emitted_any_episode = false;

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
                "resumed_episodes": state.completed,
                "existing_records": state.total_records,
            }),
        );
    }

    for task in TaskKind::phase0_tasks() {
        for config in AblationConfig::ALL {
            for epsilon in EPSILON_LEVELS {
                for seed in 0..(seeds as u64) {
                    let all_present = expected_rungs.iter().all(|&b| {
                        state.completed_keys.contains(&(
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

                    let should_emit_steps = emitter.is_some()
                        && (!emitted_any_episode
                            || state.completed.is_multiple_of(8)
                            || state.completed + 1 == total_runs);
                    let emit_episode = if should_emit_steps {
                        emitted_any_episode = true;
                        emitter.as_mut()
                    } else {
                        None
                    };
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
                        if state.completed_keys.insert(record_resume_key(rec)) {
                            let line = serde_json::to_string(rec)
                                .map_err(|e| format!("serialize record: {e}"))?;
                            writeln!(writer, "{line}")
                                .map_err(|e| format!("write {}: {e}", pilot_path.display()))?;
                            if let Some((mp, mw)) = mirror_writer.as_mut() {
                                writeln!(mw, "{line}")
                                    .map_err(|e| format!("write mirror {}: {e}", mp.display()))?;
                            }
                            state.total_records += 1;
                        }
                    }
                    writer
                        .flush()
                        .map_err(|e| format!("flush {}: {e}", pilot_path.display()))?;
                    if let Some((mp, mw)) = mirror_writer.as_mut() {
                        mw.flush()
                            .map_err(|e| format!("flush mirror {}: {e}", mp.display()))?;
                    }

                    state.completed += 1;
                    if let Some(last) = recs.last() {
                        if last.solved {
                            state.solved_total += 1;
                        }
                        let entry = state
                            .cfg_counts
                            .entry(last.config.clone())
                            .or_insert((0, 0));
                        entry.0 += 1;
                        if last.solved {
                            entry.1 += 1;
                        }
                        emit_pilot_episode_spindle(
                            &mut spindle,
                            last,
                            state.completed,
                            state.solved_total,
                        );
                        if let Some(em) = emitter.as_mut() {
                            emit_pilot_progress(
                                em,
                                last,
                                state.completed,
                                total_runs,
                                state.solved_total,
                                &state.cfg_counts,
                                &mut recent_events,
                            );
                        }
                    }
                }
            }
        }
    }

    let duration_ns = pilot_start.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
    emit_pilot_finish_spindle(
        &mut spindle,
        state.total_records,
        state.solved_total,
        state.completed,
        seeds,
        opts.max_budget,
        duration_ns,
    );

    let p_str = pilot_path.display().to_string();
    Ok(PilotSummary {
        records_written: state.total_records,
        crafter_file: p_str.clone(),
        zendo_file: p_str,
    })
}
