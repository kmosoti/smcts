use crate::spindle::{SpindleSink, resolve_spindle_socket};
use crate::telemetry::PilotRecord;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub struct WatchSpindleTailer {
    pilot_file: PathBuf,
    events_file: PathBuf,
    pilot_offset: u64,
    events_offset: u64,
    sink: SpindleSink,
}

impl WatchSpindleTailer {
    #[must_use]
    pub fn new(live_dir: &Path, explicit_socket: Option<&Path>) -> Self {
        let resolved = resolve_spindle_socket(explicit_socket);
        let sink = SpindleSink::connect(resolved.as_deref());
        Self {
            pilot_file: live_dir.join("pilot.jsonl"),
            events_file: live_dir.join("events.jsonl"),
            pilot_offset: 0,
            events_offset: 0,
            sink,
        }
    }

    pub fn poll(&mut self) {
        if !self.sink.is_active() {
            return;
        }
        for line in read_new_lines(&self.pilot_file, &mut self.pilot_offset) {
            if let Ok(rec) = serde_json::from_str::<PilotRecord>(&line) {
                self.sink.record_json_log(
                    "smcts-pilot",
                    "info",
                    serde_json::to_value(&rec).unwrap_or_default(),
                );
            }
        }
        for line in read_new_lines(&self.events_file, &mut self.events_offset) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
                self.sink.record_event("a2ui_event", val);
            }
        }
    }

    pub fn finish(&mut self) {
        self.sink.finish();
    }
}

fn read_new_lines(path: &Path, offset: &mut u64) -> Vec<String> {
    let Ok(meta) = fs::metadata(path) else {
        return Vec::new();
    };
    let len = meta.len();
    if len < *offset {
        *offset = 0;
    }
    if len == *offset {
        return Vec::new();
    }
    let Ok(mut f) = File::open(path) else {
        return Vec::new();
    };
    if f.seek(SeekFrom::Start(*offset)).is_err() {
        return Vec::new();
    }
    let mut buf = String::new();
    if f.read_to_string(&mut buf).is_err() {
        return Vec::new();
    }
    if let Some(last_nl) = buf.rfind('\n') {
        let complete = &buf[..=last_nl];
        *offset += complete.len() as u64;
        complete
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect()
    } else {
        Vec::new()
    }
}
