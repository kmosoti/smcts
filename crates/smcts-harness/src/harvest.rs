use crate::config::TaskKind;
use crate::harvest_env::{harvest_crafter_episode, harvest_zendo_episode};
pub use crate::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use smcts_jepa::LATENT_DIM;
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
            base_seed: 10_000,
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
    pub crafter_transitions: usize,
    pub zendo_transitions: usize,
    pub feasible_transitions: usize,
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

fn write_split(
    dir: &Path,
    filename: &str,
    seed_start: u64,
    seed_count: usize,
    max_steps: u16,
    rebalance: bool,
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
    if rebalance {
        // Assign fresh episode_id values per cloned episode so duplicate (episode_id, step)
        // keys never collide and break contiguous multi-step rollout sequence building.
        // At most 2 clones per episode: 1 milestone/zendo pass + 1 rare-transition full-episode pass.
        let mut remap = std::collections::BTreeMap::new();
        let mut rare_eps = std::collections::BTreeSet::new();
        let mut extra = Vec::new();
        for r in &records {
            if (r.env == "crafter" && r.progress >= 0.45) || r.env == "zendo" {
                let new_ep = *remap.entry(r.episode_id).or_insert_with(|| {
                    let id = *next_episode_id;
                    *next_episode_id += 1;
                    id
                });
                let mut cloned = r.clone();
                cloned.episode_id = new_ep;
                extra.push(cloned);
            }
            if r.env == "crafter" && ((r.action >= 7 && r.feasible) || r.progress >= 0.25) {
                rare_eps.insert(r.episode_id);
            }
        }
        let mut rare_remap = std::collections::BTreeMap::new();
        for r in &records {
            if rare_eps.contains(&r.episode_id) {
                let new_ep = *rare_remap.entry(r.episode_id).or_insert_with(|| {
                    let id = *next_episode_id;
                    *next_episode_id += 1;
                    id
                });
                let mut cloned = r.clone();
                cloned.episode_id = new_ep;
                extra.push(cloned);
            }
        }
        records.extend(extra);
    }

    let path = dir.join(filename);
    let mut raw_buf = Vec::with_capacity(records.len() * 256);
    let mut crafter_transitions = 0usize;
    let mut zendo_transitions = 0usize;
    let mut feasible_transitions = 0usize;
    for r in &records {
        if r.env == "crafter" {
            crafter_transitions += 1;
        } else {
            zendo_transitions += 1;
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

    Ok(HarvestSplitSummary {
        file: filename.to_string(),
        seed_start,
        seed_count,
        episodes,
        transitions: records.len(),
        crafter_transitions,
        zendo_transitions,
        feasible_transitions,
        sha256,
    })
}

pub fn run_harvest(opts: &HarvestOptions) -> Result<HarvestManifest, String> {
    run_harvest_with_rebalance(opts, false)
}

pub fn run_harvest_with_rebalance(
    opts: &HarvestOptions,
    rebalance_milestones: bool,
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
        rebalance_milestones,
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
    let mut rebalance_milestones = false;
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
            "--rebalance-milestones" => rebalance_milestones = true,
            other => return Err(format!("unknown flag for harvest: {other}")),
        }
        i += 1;
    }
    Ok((opts, rebalance_milestones))
}
