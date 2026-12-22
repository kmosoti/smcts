use crate::config::{AblationConfig, EPSILON_LEVELS, RunSpec, TaskKind};
use crate::crafter_runner::run_crafter_ladder;
use crate::telemetry::{PilotRecord, write_jsonl};
use crate::zendo_runner::run_zendo_ladder;
use serde::{Deserialize, Serialize};
use smcts_jepa::EpsilonLevel;
use std::path::PathBuf;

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

pub fn run_single_ladder(
    task: TaskKind,
    config: AblationConfig,
    epsilon: EpsilonLevel,
    max_budget: u32,
    seed: u64,
) -> Result<Vec<PilotRecord>, String> {
    match task {
        TaskKind::Crafter(ct) => run_crafter_ladder(ct, config, epsilon, max_budget, seed),
        TaskKind::Zendo(zf) => run_zendo_ladder(zf, config, epsilon, max_budget, seed),
    }
}

pub fn run_single(spec: RunSpec) -> Result<PilotRecord, String> {
    let ladder = run_single_ladder(spec.task, spec.config, spec.epsilon, spec.budget, spec.seed)?;
    ladder
        .into_iter()
        .last()
        .ok_or_else(|| "empty ladder output".to_string())
}

pub fn run_pilot(opts: &PilotOptions) -> Result<PilotSummary, String> {
    let seeds = opts.seeds.max(1);
    let mut crafter_records = Vec::new();
    let mut zendo_records = Vec::new();

    for task in TaskKind::all_tasks() {
        for config in AblationConfig::ALL {
            for epsilon in EPSILON_LEVELS {
                for seed in 0..(seeds as u64) {
                    let recs = run_single_ladder(task, config, epsilon, opts.max_budget, seed)?;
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
