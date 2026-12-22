use serde::{Deserialize, Serialize};
use smcts_jepa::EpsilonLevel;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PilotRecord {
    pub env: String,
    pub task: String,
    pub config: String,
    pub epsilon: f64,
    pub budget: u32,
    pub seed: u64,
    pub solved: bool,
    pub steps: u32,
    pub predictor_step_evals: usize,
    pub verifier_calls: usize,
    pub symbolic_cpu_ns: u64,
    pub ood_events: usize,
    pub cegar_splits: u32,
    pub core_clauses: usize,
    pub cache_evictions: u64,
}

pub type ResumeKey = (String, String, u64, u64, String, u32);

#[must_use]
pub fn record_resume_key(rec: &PilotRecord) -> ResumeKey {
    let bps = EpsilonLevel::from_f64(rec.epsilon)
        .map_or((rec.epsilon * 10_000.0).round() as u64, |e| {
            e.basis_points()
        });
    (
        rec.env.clone(),
        rec.task.clone(),
        rec.seed,
        bps,
        rec.config.clone(),
        rec.budget,
    )
}

#[must_use]
pub fn parse_epsilon_str(s: &str) -> Option<EpsilonLevel> {
    let v: f64 = s.trim().parse().ok()?;
    EpsilonLevel::from_f64(v)
}

pub fn load_valid_jsonl_for_resume(path: &Path) -> Result<Vec<PilotRecord>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut out = Vec::new();
    let mut valid_end = 0usize;
    let mut pos = 0usize;
    while pos < bytes.len() {
        let Some(rel_nl) = bytes[pos..].iter().position(|&b| b == b'\n') else {
            // Incomplete trailing line without newline (preemption mid-write): truncate.
            break;
        };
        let next_pos = pos + rel_nl + 1;
        let slice = &bytes[pos..pos + rel_nl];
        let trimmed = std::str::from_utf8(slice).ok().map(str::trim);
        match trimmed {
            Some("") => {
                valid_end = next_pos;
            }
            Some(s) => match serde_json::from_str::<PilotRecord>(s) {
                Ok(rec) => {
                    out.push(rec);
                    valid_end = next_pos;
                }
                Err(_) => break,
            },
            None => break,
        }
        pos = next_pos;
    }

    if valid_end < bytes.len() {
        let file = OpenOptions::new()
            .write(true)
            .open(path)
            .map_err(|e| format!("open {} for truncate: {e}", path.display()))?;
        file.set_len(valid_end as u64)
            .map_err(|e| format!("truncate {}: {e}", path.display()))?;
    }
    Ok(out)
}

pub fn write_jsonl(path: &Path, records: &[PilotRecord]) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }
    let file = File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut writer = BufWriter::new(file);
    for rec in records {
        let line = serde_json::to_string(rec).map_err(|e| format!("serialize record: {e}"))?;
        writeln!(writer, "{line}").map_err(|e| format!("write {}: {e}", path.display()))?;
    }
    writer
        .flush()
        .map_err(|e| format!("flush {}: {e}", path.display()))
}

pub fn read_jsonl(path: &Path) -> Result<Vec<PilotRecord>, String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let reader = BufReader::new(file);
    let mut out = Vec::new();
    for (idx, line_res) in reader.lines().enumerate() {
        let line = line_res.map_err(|e| format!("read {}:{}: {e}", path.display(), idx + 1))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let rec: PilotRecord = serde_json::from_str(trimmed)
            .map_err(|e| format!("parse {}:{}: {e}", path.display(), idx + 1))?;
        out.push(rec);
    }
    Ok(out)
}
