use crate::config::TaskKind;
use crate::harvest_env::{
    harvest_crafter_curriculum_episode, harvest_crafter_episode, harvest_zendo_episode,
};
pub use crate::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use smcts_jepa::LATENT_DIM;
use smcts_verifier::{CrafterAction, CrafterTask};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

pub const HARVEST_SCHEMA_VERSION: &str = "smcts.trajectory.v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarvestOptions {
    pub out_dir: PathBuf,
    pub train_seeds: usize,
    pub val_seeds: usize,
    pub cal_seeds: usize,
    pub max_steps: u16,
    pub base_seed: u64,
}

impl Default for HarvestOptions {
    fn default() -> Self {
        Self {
            out_dir: PathBuf::from("runs/phase1-data"),
            train_seeds: 60,
            val_seeds: 10,
            cal_seeds: 25,
            max_steps: 128,
            base_seed: 30_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrajectoryRecord {
    pub schema: String,
    pub env: String,
    pub task: String,
    pub episode_id: u64,
    pub seed: u64,
    pub step: u16,
    pub obs_features: [f32; LATENT_DIM],
    pub local_patch: Vec<u8>,
    pub action: usize,
    pub next_obs_features: [f32; LATENT_DIM],
    pub next_local_patch: Vec<u8>,
    pub reward: f32,
    pub progress: f32,
    #[serde(default)]
    pub delta_progress: f32,
    pub feasible: bool,
    pub terminal: bool,
    #[serde(default)]
    pub domain_id: u8,
    #[serde(default)]
    pub rule_index: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarvestSplitSummary {
    pub file: String,
    pub seed_start: u64,
    pub seed_count: usize,
    pub episodes: usize,
    pub transitions: usize,
    #[serde(default)]
    pub distinct_transitions: usize,
    #[serde(default)]
    pub copied_transitions: usize,
    pub crafter_transitions: usize,
    pub zendo_transitions: usize,
    pub feasible_transitions: usize,
    #[serde(default)]
    pub distinct_feasible_by_action: BTreeMap<String, usize>,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarvestManifest {
    pub schema: String,
    pub base_seed: u64,
    pub max_steps: u16,
    pub train: HarvestSplitSummary,
    pub val: HarvestSplitSummary,
    pub d_cal: HarvestSplitSummary,
}

fn transition_content_hash(r: &TrajectoryRecord) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mix = |st: &mut u64, b: u8| {
        *st ^= u64::from(b);
        *st = st.wrapping_mul(0x0100_0000_01b3);
    };
    mix(&mut h, r.domain_id);
    for &b in (r.action as u64).to_le_bytes().iter() {
        mix(&mut h, b);
    }
    for &v in r.obs_features.iter().chain(r.next_obs_features.iter()) {
        for &b in v.to_bits().to_le_bytes().iter() {
            mix(&mut h, b);
        }
    }
    for &b in r.local_patch.iter().chain(r.next_local_patch.iter()) {
        mix(&mut h, b);
    }
    mix(&mut h, u8::from(r.feasible));
    h
}

fn write_split(
    dir: &Path,
    filename: &str,
    seed_start: u64,
    seed_count: usize,
    max_steps: u16,
    curriculum_prefixes: bool,
    next_episode_id: &mut u64,
) -> Result<HarvestSplitSummary, String> {
    let tasks = TaskKind::all_tasks();
    let mut records = Vec::new();
    let mut episodes = 0usize;
    for offset in 0..seed_count {
        let seed = seed_start + offset as u64;
        for &tk in &tasks {
            let ep_id = *next_episode_id;
            *next_episode_id += 1;
            episodes += 1;
            match tk {
                TaskKind::Crafter(ct) => {
                    harvest_crafter_episode(ct, seed, ep_id, max_steps, &mut records);
                }
                TaskKind::Zendo(zf) => {
                    harvest_zendo_episode(zf, seed, ep_id, max_steps, &mut records);
                }
            }
        }
    }
    if curriculum_prefixes {
        // Zero episode cloning: fast-forward 35% of training seeds into varied milestone
        // prerequisite states and record novel transitions from new coordinates.
        let curr_tasks = [
            CrafterTask::WoodPickaxe,
            CrafterTask::StonePickaxe,
            CrafterTask::IronPickaxe,
            CrafterTask::SurvivalHazard,
        ];
        for offset in 0..seed_count {
            if offset % 20 >= 7 {
                continue;
            }
            let seed = seed_start + offset as u64;
            let ct = curr_tasks[offset % curr_tasks.len()];
            let ep_id = *next_episode_id;
            *next_episode_id += 1;
            episodes += 1;
            harvest_crafter_curriculum_episode(ct, seed, ep_id, max_steps, offset, &mut records);
        }
    }

    // Deduplicate transitions by content hash so `copied_transitions == 0` strictly.
    let mut seen_hashes = BTreeSet::new();
    let mut deduped = Vec::with_capacity(records.len());
    for r in records {
        if seen_hashes.insert(transition_content_hash(&r)) {
            deduped.push(r);
        }
    }

    let path = dir.join(filename);
    let mut raw_buf = Vec::with_capacity(deduped.len() * 256);
    let mut crafter_transitions = 0usize;
    let mut zendo_transitions = 0usize;
    let mut feasible_transitions = 0usize;
    let mut distinct_feasible_by_action: BTreeMap<String, usize> = BTreeMap::new();
    for r in &deduped {
        if r.env == "crafter" {
            crafter_transitions += 1;
            if r.feasible
                && let Some(act) = CrafterAction::from_index(r.action as u8)
            {
                *distinct_feasible_by_action
                    .entry(act.name().to_string())
                    .or_insert(0) += 1;
            }
        } else {
            zendo_transitions += 1;
            if r.feasible {
                let label = if r.action < smcts_jepa::ZENDO_EXP_COUNT {
                    "zendo_test_koan"
                } else {
                    "zendo_submit_rule"
                };
                *distinct_feasible_by_action
                    .entry(label.to_string())
                    .or_insert(0) += 1;
            }
        }
        if r.feasible {
            feasible_transitions += 1;
        }
        let line = serde_json::to_string(r).map_err(|e| format!("serialize record: {e}"))?;
        raw_buf.extend_from_slice(line.as_bytes());
        raw_buf.push(b'\n');
    }
    let sha256 = sha256_hex(&raw_buf);
    let f = File::create(&path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut w = BufWriter::new(f);
    w.write_all(&raw_buf)
        .map_err(|e| format!("write {}: {e}", path.display()))?;
    w.flush()
        .map_err(|e| format!("flush {}: {e}", path.display()))?;

    let n = deduped.len();
    Ok(HarvestSplitSummary {
        file: filename.to_string(),
        seed_start,
        seed_count,
        episodes,
        transitions: n,
        distinct_transitions: n,
        copied_transitions: 0,
        crafter_transitions,
        zendo_transitions,
        feasible_transitions,
        distinct_feasible_by_action,
        sha256,
    })
}

pub fn run_harvest(opts: &HarvestOptions) -> Result<HarvestManifest, String> {
    run_harvest_with_rebalance(opts, false)
}

pub fn run_harvest_with_rebalance(
    opts: &HarvestOptions,
    curriculum_prefixes: bool,
) -> Result<HarvestManifest, String> {
    if opts.train_seeds == 0 || opts.val_seeds == 0 || opts.cal_seeds == 0 {
        return Err("train_seeds, val_seeds, and cal_seeds must all be >= 1".to_string());
    }
    fs::create_dir_all(&opts.out_dir)
        .map_err(|e| format!("create harvest dir {}: {e}", opts.out_dir.display()))?;

    let mut ep_id = 0u64;
    let train_start = opts.base_seed;
    let val_start = train_start + opts.train_seeds as u64;
    let cal_start = val_start + opts.val_seeds as u64;

    let train = write_split(
        &opts.out_dir,
        "train.jsonl",
        train_start,
        opts.train_seeds,
        opts.max_steps,
        curriculum_prefixes,
        &mut ep_id,
    )?;
    let val = write_split(
        &opts.out_dir,
        "val.jsonl",
        val_start,
        opts.val_seeds,
        opts.max_steps,
        false,
        &mut ep_id,
    )?;
    let d_cal = write_split(
        &opts.out_dir,
        "d_cal.jsonl",
        cal_start,
        opts.cal_seeds,
        opts.max_steps,
        false,
        &mut ep_id,
    )?;

    let manifest = HarvestManifest {
        schema: HARVEST_SCHEMA_VERSION.to_string(),
        base_seed: opts.base_seed,
        max_steps: opts.max_steps,
        train,
        val,
        d_cal,
    };
    let mpath = opts.out_dir.join("manifest.json");
    let mjson =
        serde_json::to_string_pretty(&manifest).map_err(|e| format!("serialize manifest: {e}"))?;
    fs::write(&mpath, mjson).map_err(|e| format!("write {}: {e}", mpath.display()))?;
    Ok(manifest)
}

pub fn parse_harvest_args(args: &[String]) -> Result<HarvestOptions, String> {
    parse_harvest_args_ext(args).map(|(opts, _)| opts)
}

pub fn parse_harvest_args_ext(args: &[String]) -> Result<(HarvestOptions, bool), String> {
    let mut opts = HarvestOptions::default();
    let mut curriculum = false;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let next_val = |idx: &mut usize| -> Result<String, String> {
            *idx += 1;
            args.get(*idx)
                .cloned()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--out" => opts.out_dir = PathBuf::from(next_val(&mut i)?),
            "--train-seeds" => {
                let v = next_val(&mut i)?;
                opts.train_seeds = v
                    .parse()
                    .map_err(|_| format!("invalid --train-seeds: {v}"))?;
            }
            "--val-seeds" => {
                let v = next_val(&mut i)?;
                opts.val_seeds = v.parse().map_err(|_| format!("invalid --val-seeds: {v}"))?;
            }
            "--cal-seeds" => {
                let v = next_val(&mut i)?;
                opts.cal_seeds = v.parse().map_err(|_| format!("invalid --cal-seeds: {v}"))?;
            }
            "--max-steps" => {
                let v = next_val(&mut i)?;
                opts.max_steps = v.parse().map_err(|_| format!("invalid --max-steps: {v}"))?;
            }
            "--base-seed" => {
                let v = next_val(&mut i)?;
                opts.base_seed = v.parse().map_err(|_| format!("invalid --base-seed: {v}"))?;
            }
            "--curriculum-prefixes" | "--rebalance-milestones" => curriculum = true,
            other => return Err(format!("unknown flag for harvest: {other}")),
        }
        i += 1;
    }
    Ok((opts, curriculum))
}
