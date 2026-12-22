use crate::a2ui::{A2uiFrame, PilotStreamModel, bootstrap_frame};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveEventLine {
    pub seq: u64,
    pub timestamp_ms: u64,
    pub kind: String,
    pub payload: serde_json::Value,
}

#[derive(Debug)]
pub struct LiveEmitter {
    dir: PathBuf,
    seq: u64,
    last_frame: Option<A2uiFrame>,
    pilot_overlay: Option<PilotStreamModel>,
}

#[must_use]
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

impl LiveEmitter {
    pub fn new(dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(dir).map_err(|e| format!("create live dir {}: {e}", dir.display()))?;
        Ok(Self {
            dir: dir.to_path_buf(),
            seq: 0,
            last_frame: None,
            pilot_overlay: None,
        })
    }

    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    #[must_use]
    pub const fn seq(&self) -> u64 {
        self.seq
    }

    pub fn set_pilot_overlay(&mut self, overlay: Option<PilotStreamModel>) {
        self.pilot_overlay = overlay;
    }

    #[must_use]
    pub fn latest_frame_or_bootstrap(&self) -> A2uiFrame {
        self.last_frame.clone().unwrap_or_else(bootstrap_frame)
    }

    pub fn emit_frame(
        &mut self,
        kind: &str,
        frame: &mut A2uiFrame,
        payload: serde_json::Value,
    ) -> Result<(), String> {
        if let Some(ref ps) = self.pilot_overlay
            && frame.data_model.pilot_stream.total_runs <= 1
        {
            let cur_label = frame.data_model.pilot_stream.current_label.clone();
            let cur_cfg = frame.data_model.pilot_stream.current_config.clone();
            let cur_eps = frame.data_model.pilot_stream.current_epsilon;
            let mut merged = ps.clone();
            if !cur_label.is_empty() {
                merged.current_label = cur_label;
            }
            if !cur_cfg.is_empty() {
                merged.current_config = cur_cfg;
                merged.current_epsilon = cur_eps;
            }
            frame.data_model.pilot_stream = merged;
        }

        self.seq = self.seq.saturating_add(1);
        let ts = now_ms();
        frame.seq = self.seq;
        frame.timestamp_ms = ts;

        let tmp_path = self.dir.join(".surface.json.tmp");
        let dst_path = self.dir.join("surface.json");
        let json = serde_json::to_string(frame).map_err(|e| format!("serialize frame: {e}"))?;
        {
            let f = File::create(&tmp_path)
                .map_err(|e| format!("create {}: {e}", tmp_path.display()))?;
            let mut w = BufWriter::new(f);
            w.write_all(json.as_bytes())
                .map_err(|e| format!("write {}: {e}", tmp_path.display()))?;
            w.flush()
                .map_err(|e| format!("flush {}: {e}", tmp_path.display()))?;
        }
        fs::rename(&tmp_path, &dst_path)
            .map_err(|e| format!("rename to {}: {e}", dst_path.display()))?;

        let evt_path = self.dir.join("events.jsonl");
        let line = serde_json::to_string(&LiveEventLine {
            seq: self.seq,
            timestamp_ms: ts,
            kind: kind.to_string(),
            payload,
        })
        .map_err(|e| format!("serialize event: {e}"))?;
        let mut ef = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&evt_path)
            .map_err(|e| format!("open {}: {e}", evt_path.display()))?;
        writeln!(ef, "{line}").map_err(|e| format!("append {}: {e}", evt_path.display()))?;
        ef.flush()
            .map_err(|e| format!("flush {}: {e}", evt_path.display()))?;
        self.last_frame = Some(frame.clone());
        Ok(())
    }
}
