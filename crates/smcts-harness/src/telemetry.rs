use serde::{Deserialize, Serialize};
use smcts_jepa::EpsilonLevel;
use std::fs::{self, File};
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

#[must_use]
pub fn parse_epsilon_str(s: &str) -> Option<EpsilonLevel> {
    let v: f64 = s.trim().parse().ok()?;
    EpsilonLevel::from_f64(v)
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
