use crate::pilot_live::emit_episode_metrics;
use crate::spindle::{RecordOutcome, SpindleSink, resolve_spindle_socket};
use crate::telemetry::{PilotRecord, ResumeKey, record_resume_key};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};

const MAX_PILOT_LINES_PER_POLL: usize = 8;
const MAX_EVENT_LINES_PER_POLL: usize = 8;
const MAX_SEEN_PILOT_KEYS: usize = 65_536;

enum BatchStep {
    Advance,
    Stop,
}

pub struct WatchSpindleTailer {
    live_pilot_file: PathBuf,
    parent_pilot_file: Option<PathBuf>,
    events_file: PathBuf,
    live_pilot_offset: u64,
    parent_pilot_offset: u64,
    events_offset: u64,
    seen_pilot_keys: BTreeSet<ResumeKey>,
    sink: SpindleSink,
}

fn normalize_dir(dir: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(dir) {
        return canon;
    }
    let abs = if dir.is_absolute() {
        dir.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(dir)
    } else {
        dir.to_path_buf()
    };
    let mut norm = PathBuf::new();
    for comp in abs.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                norm.pop();
            }
            other => norm.push(other.as_os_str()),
        }
    }
    norm
}

impl WatchSpindleTailer {
    #[must_use]
    pub fn new(live_dir: &Path, explicit_socket: Option<&Path>) -> Self {
        let resolved = resolve_spindle_socket(explicit_socket);
        let sink = SpindleSink::connect(resolved.as_deref());
        let norm_live = normalize_dir(live_dir);
        let live_pilot_file = norm_live.join("pilot.jsonl");
        let parent_pilot_file = norm_live
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.join("pilot.jsonl"))
            .filter(|p| p != &live_pilot_file);
        Self {
            live_pilot_file,
            parent_pilot_file,
            events_file: norm_live.join("events.jsonl"),
            live_pilot_offset: 0,
            parent_pilot_offset: 0,
            events_offset: 0,
            seen_pilot_keys: BTreeSet::new(),
            sink,
        }
    }

    pub fn poll(&mut self) {
        if !self.sink.is_active() {
            return;
        }
        let mut truncated = check_truncated(&self.live_pilot_file, &mut self.live_pilot_offset);
        if let Some(ref pf) = self.parent_pilot_file
            && check_truncated(pf, &mut self.parent_pilot_offset)
        {
            truncated = true;
        }
        if truncated {
            self.seen_pilot_keys.clear();
        }
        let _ = check_truncated(&self.events_file, &mut self.events_offset);

        let live_path = self.live_pilot_file.clone();
        let mut live_off = self.live_pilot_offset;
        process_bounded_lines(
            &live_path,
            &mut live_off,
            MAX_PILOT_LINES_PER_POLL,
            |line| self.handle_pilot_line(line),
        );
        self.live_pilot_offset = live_off;

        if let Some(parent_path) = self.parent_pilot_file.clone()
            && self.sink.is_active()
        {
            let mut parent_off = self.parent_pilot_offset;
            process_bounded_lines(
                &parent_path,
                &mut parent_off,
                MAX_PILOT_LINES_PER_POLL,
                |line| self.handle_pilot_line(line),
            );
            self.parent_pilot_offset = parent_off;
        }

        if self.sink.is_active() {
            let events_path = self.events_file.clone();
            let mut events_off = self.events_offset;
            process_bounded_lines(
                &events_path,
                &mut events_off,
                MAX_EVENT_LINES_PER_POLL,
                |line| self.handle_event_line(line),
            );
            self.events_offset = events_off;
        }
    }

    fn handle_pilot_line(&mut self, line: &str) -> BatchStep {
        let Ok(rec) = serde_json::from_str::<PilotRecord>(line) else {
            return BatchStep::Advance;
        };
        let key = record_resume_key(&rec);
        if self.seen_pilot_keys.contains(&key) {
            return BatchStep::Advance;
        }
        if !self.sink.is_active() {
            return BatchStep::Stop;
        }
        let payload = serde_json::to_value(&rec).unwrap_or_default();
        match self
            .sink
            .record_json_log_checked("smcts-pilot", "info", payload)
        {
            RecordOutcome::Transient | RecordOutcome::Inactive => return BatchStep::Stop,
            RecordOutcome::Rejected => return BatchStep::Advance,
            RecordOutcome::Accepted => {}
        }
        if self.seen_pilot_keys.len() >= MAX_SEEN_PILOT_KEYS {
            self.seen_pilot_keys.pop_first();
        }
        self.seen_pilot_keys.insert(key);
        emit_episode_metrics(&mut self.sink, &rec, true, false);
        BatchStep::Advance
    }

    fn handle_event_line(&mut self, line: &str) -> BatchStep {
        let Ok(val) = serde_json::from_str::<serde_json::Value>(line) else {
            return BatchStep::Advance;
        };
        if !self.sink.is_active() {
            return BatchStep::Stop;
        }
        match self.sink.record_event_checked("a2ui_event", val.clone()) {
            RecordOutcome::Transient | RecordOutcome::Inactive => return BatchStep::Stop,
            RecordOutcome::Rejected => return BatchStep::Advance,
            RecordOutcome::Accepted => {}
        }
        match val.get("kind").and_then(|k| k.as_str()) {
            Some("crafter_step" | "zendo_step") => {
                if let Some(step) = val
                    .get("payload")
                    .and_then(|p| p.get("step"))
                    .and_then(|s| s.as_f64())
                    .filter(|v| v.is_finite() && *v >= 0.0)
                {
                    self.sink
                        .record_metric("smcts.live.step", "steps", step, "gauge", false);
                }
            }
            Some("episode_complete") => self.emit_episode_complete(&val),
            _ => {}
        }
        BatchStep::Advance
    }

    fn emit_episode_complete(&mut self, val: &serde_json::Value) {
        let payload = val
            .get("payload")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        self.sink
            .record_json_log("smcts-harness", "info", payload.clone());
        let env = payload["env"].as_str().unwrap_or("unknown");
        let task = payload["task"].as_str().unwrap_or("unknown");
        let seed = payload["seed"].as_u64().unwrap_or(0);
        let duration_ns = payload["duration_ns"].as_u64().unwrap_or(0);
        let run_id = format!("{env}-{task}-{seed}");
        self.sink
            .record_agent_run("smcts-harness", &run_id, duration_ns, "ok");
        if let Ok(rec) = serde_json::from_value::<PilotRecord>(payload) {
            emit_episode_metrics(&mut self.sink, &rec, true, true);
        }
    }

    pub fn finish(&mut self) {
        self.sink.finish();
    }
}

fn check_truncated(path: &Path, offset: &mut u64) -> bool {
    if let Ok(meta) = fs::metadata(path)
        && meta.len() < *offset
    {
        *offset = 0;
        return true;
    }
    false
}

fn process_bounded_lines(
    path: &Path,
    offset: &mut u64,
    max_lines: usize,
    mut on_line: impl FnMut(&str) -> BatchStep,
) {
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    if meta.len() <= *offset {
        return;
    }
    let Ok(mut file) = File::open(path) else {
        return;
    };
    if file.seek(SeekFrom::Start(*offset)).is_err() {
        return;
    }
    let mut reader = BufReader::new(file);
    let mut buf = Vec::new();
    for _ in 0..max_lines {
        buf.clear();
        let Ok(n) = reader.read_until(b'\n', &mut buf) else {
            break;
        };
        if n == 0 || !buf.ends_with(b"\n") {
            break;
        }
        let Ok(text) = std::str::from_utf8(&buf) else {
            *offset += n as u64;
            continue;
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            *offset += n as u64;
            continue;
        }
        match on_line(trimmed) {
            BatchStep::Advance => *offset += n as u64,
            BatchStep::Stop => break,
        }
    }
}
