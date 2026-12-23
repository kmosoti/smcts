use crate::a2ui::PilotStreamModel;
use crate::live_emitter::LiveEmitter;
use crate::spindle::SpindleSink;
use crate::telemetry::{PilotRecord, ResumeKey, load_valid_jsonl_for_resume, record_resume_key};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

#[must_use]
pub fn resolve_spindle_socket(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        return Some(p.to_path_buf());
    }
    for key in ["FABRIC_SPINDLE_SOCKET", "SPINDLE_SOCKET"] {
        if let Some(v) = std::env::var_os(key).filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(v));
        }
    }
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(|d| PathBuf::from(d).join("spindle/spindle.sock"))
        .filter(|p| p.exists())
}

pub(crate) struct ResumedPilotState {
    pub existing: Vec<PilotRecord>,
    pub completed_keys: BTreeSet<ResumeKey>,
    pub cfg_counts: BTreeMap<String, (usize, usize)>,
    pub solved_total: usize,
    pub completed: usize,
    pub total_records: usize,
}

pub(crate) fn load_resumed_state(
    pilot_path: &Path,
    resume: bool,
    final_rung: u32,
) -> Result<ResumedPilotState, String> {
    let existing = if resume {
        load_valid_jsonl_for_resume(pilot_path)?
    } else {
        Vec::new()
    };
    let mut completed_keys = BTreeSet::new();
    let mut cfg_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut solved_total = 0usize;
    let mut completed = 0usize;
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
    let total_records = existing.len();
    Ok(ResumedPilotState {
        existing,
        completed_keys,
        cfg_counts,
        solved_total,
        completed,
        total_records,
    })
}

pub(crate) fn paths_match(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

pub(crate) fn open_mirrored_writer(
    live_dir: Option<&Path>,
    out_dir: &Path,
    resume: bool,
    existing: &[PilotRecord],
) -> Result<Option<(PathBuf, BufWriter<File>)>, String> {
    let Some(dir) = live_dir else {
        return Ok(None);
    };
    if paths_match(dir, out_dir) {
        return Ok(None);
    }
    fs::create_dir_all(dir)
        .map_err(|e| format!("create mirror live dir {}: {e}", dir.display()))?;
    let mirror_path = dir.join("pilot.jsonl");
    let file = File::create(&mirror_path)
        .map_err(|e| format!("create mirror {}: {e}", mirror_path.display()))?;
    let mut writer = BufWriter::new(file);
    if resume {
        for rec in existing {
            let line =
                serde_json::to_string(rec).map_err(|e| format!("serialize mirror record: {e}"))?;
            writeln!(writer, "{line}")
                .map_err(|e| format!("write mirror {}: {e}", mirror_path.display()))?;
        }
        writer
            .flush()
            .map_err(|e| format!("flush mirror {}: {e}", mirror_path.display()))?;
    }
    Ok(Some((mirror_path, writer)))
}

pub(crate) fn emit_episode_metrics(
    spindle: &mut SpindleSink,
    rec: &PilotRecord,
    include_solved: bool,
    include_cpu_and_ood: bool,
) {
    if include_solved {
        spindle.record_metric(
            "smcts.episode.solved",
            "1",
            if rec.solved { 1.0 } else { 0.0 },
            "gauge",
            false,
        );
    }
    spindle.record_metric(
        "smcts.episode.steps",
        "steps",
        f64::from(rec.steps),
        "gauge",
        false,
    );
    spindle.record_metric(
        "smcts.predictor.evals",
        "evals",
        rec.predictor_step_evals as f64,
        "counter",
        false,
    );
    spindle.record_metric(
        "smcts.verifier.calls",
        "calls",
        rec.verifier_calls as f64,
        "counter",
        false,
    );
    if include_cpu_and_ood {
        spindle.record_metric(
            "smcts.symbolic.cpu_ns",
            "ns",
            rec.symbolic_cpu_ns as f64,
            "counter",
            false,
        );
        spindle.record_metric(
            "smcts.ood.events",
            "events",
            rec.ood_events as f64,
            "counter",
            false,
        );
    }
}

pub(crate) fn emit_single_spindle(spindle: &mut SpindleSink, rec: &PilotRecord, duration_ns: u64) {
    if !spindle.is_active() {
        return;
    }
    let val = serde_json::to_value(rec).unwrap_or_default();
    spindle.record_json_log("smcts-harness", "info", val);
    spindle.record_event(
        "episode_complete",
        serde_json::json!({
            "env": rec.env,
            "task": rec.task,
            "config": rec.config,
            "epsilon": rec.epsilon,
            "budget": rec.budget,
            "seed": rec.seed,
            "solved": rec.solved,
            "steps": rec.steps,
        }),
    );
    let run_id = format!("{}-{}-{}", rec.env, rec.task, rec.seed);
    spindle.record_agent_run("smcts-harness", &run_id, duration_ns, "ok");
    emit_episode_metrics(spindle, rec, true, true);
    spindle.finish();
}

pub(crate) fn emit_single_spindle_error(spindle: &mut SpindleSink, run_id: &str, duration_ns: u64) {
    if !spindle.is_active() {
        return;
    }
    spindle.record_agent_run("smcts-harness", run_id, duration_ns, "error");
    spindle.finish();
}

pub(crate) fn emit_pilot_episode_spindle(
    spindle: &mut SpindleSink,
    last: &PilotRecord,
    completed: usize,
    solved_total: usize,
) {
    if !spindle.is_active() {
        return;
    }
    spindle.record_json_log(
        "smcts-pilot",
        "info",
        serde_json::to_value(last).unwrap_or_default(),
    );
    spindle.record_metric(
        "smcts.pilot.completed_episodes",
        "episodes",
        completed as f64,
        "gauge",
        false,
    );
    spindle.record_metric(
        "smcts.pilot.solved_episodes",
        "episodes",
        solved_total as f64,
        "gauge",
        false,
    );
    emit_episode_metrics(spindle, last, false, false);
    spindle.record_metric(
        "smcts.ood.events",
        "events",
        last.ood_events as f64,
        "counter",
        false,
    );
}

pub(crate) fn emit_pilot_finish_spindle(
    spindle: &mut SpindleSink,
    total_records: usize,
    solved_total: usize,
    completed: usize,
    seeds: usize,
    max_budget: u32,
    duration_ns: u64,
) {
    if !spindle.is_active() {
        return;
    }
    spindle.record_event(
        "pilot_complete",
        serde_json::json!({
            "records_written": total_records,
            "solved_episodes": solved_total,
            "completed_episodes": completed,
        }),
    );
    spindle.record_agent_run(
        "smcts-pilot",
        &format!("pilot-s{seeds}-b{max_budget}"),
        duration_ns,
        "ok",
    );
    spindle.finish();
}

pub(crate) fn solve_rates(cfg_counts: &BTreeMap<String, (usize, usize)>) -> BTreeMap<String, f64> {
    cfg_counts
        .iter()
        .map(|(k, &(n, ok))| (k.clone(), ok as f64 / n.max(1) as f64))
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_pilot_progress(
    em: &mut LiveEmitter,
    last: &PilotRecord,
    completed: usize,
    total_runs: usize,
    solved_total: usize,
    cfg_counts: &BTreeMap<String, (usize, usize)>,
    recent_events: &mut Vec<String>,
) {
    let label = format!(
        "{}/{} {} eps={} seed={} solved={}",
        last.env, last.task, last.config, last.epsilon, last.seed, last.solved
    );
    recent_events.push(label.clone());
    if recent_events.len() > 24 {
        recent_events.remove(0);
    }
    let ps = PilotStreamModel {
        completed_runs: completed,
        total_runs,
        current_label: label,
        current_config: last.config.clone(),
        current_epsilon: last.epsilon,
        solved_count: solved_total,
        solve_rate_by_config: solve_rates(cfg_counts),
        recent_events: recent_events.clone(),
    };
    let mut frame = em.latest_frame_or_bootstrap();
    frame.data_model.pilot_stream = ps.clone();
    em.set_pilot_overlay(Some(ps));
    let _ = em.emit_frame(
        "pilot_progress",
        &mut frame,
        serde_json::json!({"completed": completed, "total": total_runs, "last": last}),
    );
    if let Ok(line) = serde_json::to_string(last) {
        println!("{line}");
    }
}
