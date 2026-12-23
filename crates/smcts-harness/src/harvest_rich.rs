use crate::config::TaskKind;
use crate::harvest::{
    HARVEST_SCHEMA_VERSION, HarvestManifest, HarvestOptions, HarvestSplitSummary,
};
use crate::harvest_bin::{BinShardWriter, RichTrajectoryRecord};
use crate::harvest_dagger::{DAGGER_TASKS, harvest_crafter_dagger_episode};
pub use crate::harvest_rich_crafter::{
    harvest_crafter_rich_curriculum, harvest_crafter_rich_episode,
};
pub use crate::harvest_rich_zendo::harvest_zendo_rich_episode;
use smcts_jepa::{DOMAIN_CRAFTER, JepaCheckpoint, ZENDO_EXP_COUNT};
use smcts_verifier::{CrafterAction, CrafterTask};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichHarvestOptions {
    pub base: HarvestOptions,
    pub curriculum_prefixes: bool,
    pub contrastive_negatives: bool,
    pub workers: usize,
}

fn harvest_seed_chunk(
    seed_start: u64,
    offset_range: std::ops::Range<usize>,
    ep_base: u64,
    max_steps: u16,
    curriculum: bool,
    contrastive: bool,
    dagger: Option<&JepaCheckpoint>,
) -> (usize, Vec<RichTrajectoryRecord>) {
    let tasks = TaskKind::all_tasks();
    let stride = tasks.len() as u64
        + if curriculum { 4 } else { 0 }
        + if dagger.is_some() {
            DAGGER_TASKS.len() as u64
        } else {
            0
        };
    let mut recs = Vec::new();
    let mut eps = 0usize;
    for off in offset_range {
        let seed = seed_start + off as u64;
        let mut ep_id = ep_base + (off as u64) * stride;
        for &tk in &tasks {
            eps += 1;
            match tk {
                TaskKind::Crafter(ct) => {
                    harvest_crafter_rich_episode(
                        ct,
                        seed,
                        ep_id,
                        max_steps,
                        contrastive,
                        &mut recs,
                    );
                }
                TaskKind::Zendo(zf) => {
                    harvest_zendo_rich_episode(zf, seed, ep_id, max_steps, contrastive, &mut recs);
                }
            }
            ep_id += 1;
        }
        if curriculum {
            let curr = [
                CrafterTask::StonePickaxe,
                CrafterTask::IronPickaxe,
                CrafterTask::IronPickaxe,
                CrafterTask::SurvivalHazard,
            ];
            for (k, &ct) in curr.iter().enumerate() {
                eps += 1;
                harvest_crafter_rich_curriculum(
                    ct,
                    seed,
                    ep_id,
                    max_steps,
                    off.wrapping_mul(4) + k,
                    contrastive,
                    &mut recs,
                );
                ep_id += 1;
            }
        }
        if let Some(ckpt) = dagger {
            for &ct in &DAGGER_TASKS {
                eps += 1;
                harvest_crafter_dagger_episode(
                    ckpt,
                    ct,
                    seed,
                    ep_id,
                    max_steps,
                    contrastive,
                    &mut recs,
                );
                ep_id += 1;
            }
        }
    }
    (eps, recs)
}

#[allow(clippy::too_many_arguments)]
fn write_rich_split(
    dir: &Path,
    filename: &str,
    seed_start: u64,
    seed_count: usize,
    max_steps: u16,
    curriculum: bool,
    contrastive: bool,
    dagger: Option<&JepaCheckpoint>,
    workers: usize,
    ep_base: &mut u64,
) -> Result<HarvestSplitSummary, String> {
    let n_workers = workers.max(1).min(seed_count.max(1));
    let chunk_sz = seed_count.div_ceil(n_workers);
    let base_id = *ep_base;
    let stride = TaskKind::all_tasks().len() as u64
        + if curriculum { 4 } else { 0 }
        + if dagger.is_some() {
            DAGGER_TASKS.len() as u64
        } else {
            0
        };
    *ep_base += (seed_count as u64) * stride;
    let chunks: Vec<(usize, Vec<RichTrajectoryRecord>)> = std::thread::scope(|s| {
        let mut handles = Vec::with_capacity(n_workers);
        for w in 0..n_workers {
            let lo = w * chunk_sz;
            let hi = ((w + 1) * chunk_sz).min(seed_count);
            if lo >= hi {
                continue;
            }
            handles.push(s.spawn(move || {
                harvest_seed_chunk(
                    seed_start,
                    lo..hi,
                    base_id,
                    max_steps,
                    curriculum,
                    contrastive,
                    dagger,
                )
            }));
        }
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or((0, Vec::new())))
            .collect()
    });
    let mut writer = BinShardWriter::create(&dir.join(filename))?;
    let (mut episodes, mut crafter_t, mut zendo_t, mut feas_t) = (0usize, 0usize, 0usize, 0usize);
    let mut by_act: BTreeMap<String, usize> = BTreeMap::new();
    for (eps, recs) in chunks {
        episodes += eps;
        for r in &recs {
            if r.domain_id == DOMAIN_CRAFTER {
                crafter_t += 1;
                if r.is_feasible()
                    && let Some(a) = CrafterAction::from_index(r.action as u8)
                {
                    *by_act.entry(a.name().to_string()).or_insert(0) += 1;
                }
            } else {
                zendo_t += 1;
                if r.is_feasible() {
                    let lbl = if usize::from(r.action) < ZENDO_EXP_COUNT {
                        "zendo_test_koan"
                    } else {
                        "zendo_submit_rule"
                    };
                    *by_act.entry(lbl.to_string()).or_insert(0) += 1;
                }
            }
            if r.is_feasible() {
                feas_t += 1;
            }
            writer.write_record(r)?;
        }
    }
    let (n, sha256) = writer.finish()?;
    Ok(HarvestSplitSummary {
        file: filename.to_string(),
        seed_start,
        seed_count,
        episodes,
        transitions: n,
        distinct_transitions: n,
        copied_transitions: 0,
        crafter_transitions: crafter_t,
        zendo_transitions: zendo_t,
        feasible_transitions: feas_t,
        distinct_feasible_by_action: by_act,
        sha256,
    })
}

pub fn run_harvest_rich(opts: &RichHarvestOptions) -> Result<HarvestManifest, String> {
    run_harvest_rich_with_dagger(opts, None)
}

pub fn run_harvest_rich_with_dagger(
    opts: &RichHarvestOptions,
    dagger_ckpt_path: Option<&Path>,
) -> Result<HarvestManifest, String> {
    let b = &opts.base;
    if b.train_seeds == 0 || b.val_seeds == 0 || b.cal_seeds == 0 {
        return Err("train_seeds, val_seeds, and cal_seeds must all be >= 1".to_string());
    }
    let dagger_ckpt = match dagger_ckpt_path {
        Some(path) => {
            let raw = fs::read_to_string(path)
                .map_err(|e| format!("read dagger ckpt {}: {e}", path.display()))?;
            let ckpt: JepaCheckpoint =
                serde_json::from_str(&raw).map_err(|e| format!("parse dagger ckpt: {e}"))?;
            ckpt.validate()?;
            Some(ckpt)
        }
        None => None,
    };
    fs::create_dir_all(&b.out_dir).map_err(|e| format!("create {}: {e}", b.out_dir.display()))?;
    let mut ep_base = 0u64;
    let train_start = b.base_seed;
    let val_start = train_start + b.train_seeds as u64;
    let cal_start = val_start + b.val_seeds as u64;
    let train = write_rich_split(
        &b.out_dir,
        "train.bin",
        train_start,
        b.train_seeds,
        b.max_steps,
        opts.curriculum_prefixes,
        opts.contrastive_negatives,
        dagger_ckpt.as_ref(),
        opts.workers,
        &mut ep_base,
    )?;
    let val = write_rich_split(
        &b.out_dir,
        "val.bin",
        val_start,
        b.val_seeds,
        b.max_steps,
        false,
        opts.contrastive_negatives,
        None,
        opts.workers,
        &mut ep_base,
    )?;
    let d_cal = write_rich_split(
        &b.out_dir,
        "d_cal.bin",
        cal_start,
        b.cal_seeds,
        b.max_steps,
        false,
        opts.contrastive_negatives,
        None,
        opts.workers,
        &mut ep_base,
    )?;
    let manifest = HarvestManifest {
        schema: format!("{HARVEST_SCHEMA_VERSION}.bin"),
        base_seed: b.base_seed,
        max_steps: b.max_steps,
        train,
        val,
        d_cal,
    };
    let mjson =
        serde_json::to_string_pretty(&manifest).map_err(|e| format!("serialize manifest: {e}"))?;
    fs::write(b.out_dir.join("manifest.json"), mjson)
        .map_err(|e| format!("write manifest: {e}"))?;
    Ok(manifest)
}
