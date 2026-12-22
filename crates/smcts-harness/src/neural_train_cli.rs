#[cfg(feature = "neural-burn")]
use crate::harvest::{HarvestOptions, TrajectoryRecord, run_harvest_with_rebalance};
#[cfg(feature = "neural-burn")]
use std::fs;
#[cfg(feature = "neural-burn")]
use std::path::{Path, PathBuf};

#[cfg(feature = "neural-burn")]
type LoadedSplit = (
    Vec<smcts_jepa::neural_train::TrainSample>,
    Vec<(u64, u16, u8)>,
);

#[cfg(feature = "neural-burn")]
fn load_samples_with_meta(path: &Path) -> Result<LoadedSplit, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut out = Vec::new();
    let mut meta = Vec::new();
    for line in raw.lines().filter(|l| !l.trim().is_empty()) {
        let r: TrajectoryRecord =
            serde_json::from_str(line).map_err(|e| format!("parse {}: {e}", path.display()))?;
        let dom = if r.domain_id != 0 {
            r.domain_id
        } else {
            u8::from(r.env == "zendo")
        };
        meta.push((r.episode_id, r.step, dom));
        out.push(smcts_jepa::neural_train::TrainSample {
            obs: smcts_jepa::pack_obs_input(&r.obs_features, &r.local_patch),
            action: r.action,
            next_obs: smcts_jepa::pack_obs_input(&r.next_obs_features, &r.next_local_patch),
            reward: r.reward,
            progress: r.progress,
            feasible: r.feasible,
        });
    }
    Ok((out, meta))
}

#[cfg(feature = "neural-burn")]
pub fn cmd_train_jepa(args: &[String]) -> Result<(), String> {
    let mut data_dir = PathBuf::from("/data/tmp/smcts-p1a-data");
    let mut ckpt_out = PathBuf::from("/data/tmp/smcts-jepa.ckpt.json");
    let mut report_out = PathBuf::from("/data/tmp/smcts-train-report.json");
    let mut cfg = smcts_jepa::neural_train::NeuralTrainConfig::default();
    let mut opts = smcts_jepa::neural_train::Phase1aTrainOpts::default();
    let (mut harvest_if_missing, mut rebalance) = (false, false);
    let (mut train_seeds, mut val_seeds, mut cal_seeds) = (80usize, 16usize, 32usize);
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let next_v = |idx: &mut usize| -> Result<String, String> {
            *idx += 1;
            args.get(*idx)
                .cloned()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--data-dir" => data_dir = PathBuf::from(next_v(&mut i)?),
            "--out" => ckpt_out = PathBuf::from(next_v(&mut i)?),
            "--report" => report_out = PathBuf::from(next_v(&mut i)?),
            "--epochs" => cfg.epochs = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--batch-size" => {
                cfg.batch_size = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--hidden" => cfg.hidden_dim = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--lr" => cfg.lr = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--seed" => cfg.seed = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--rollout-horizon" => {
                opts.rollout_horizon = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--input-noise" => {
                opts.input_noise_std = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--denoiser-weight" => {
                opts.lambda_denoiser = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--radial-tail-weight" => {
                opts.lambda_radial_tail = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--core-mode" => {
                let v = next_v(&mut i)?;
                opts.core_mode = smcts_jepa::CoreMode::parse(&v)
                    .ok_or_else(|| format!("invalid --core-mode: {v}"))?;
            }
            "--train-seeds" => train_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--val-seeds" => val_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--cal-seeds" => cal_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--cuda" => cfg.use_cuda = true,
            "--cpu" => cfg.use_cuda = false,
            "--harvest-if-missing" => harvest_if_missing = true,
            "--rebalance-milestones" => rebalance = true,
            other => return Err(format!("unknown flag for train-jepa: {other}")),
        }
        i += 1;
    }
    if harvest_if_missing && !data_dir.join("manifest.json").exists() {
        let _ = run_harvest_with_rebalance(
            &HarvestOptions {
                out_dir: data_dir.clone(),
                train_seeds,
                val_seeds,
                cal_seeds,
                max_steps: 128,
                base_seed: 10_000,
            },
            rebalance,
        )?;
    }
    let (train, train_meta) = load_samples_with_meta(&data_dir.join("train.jsonl"))?;
    let (val, val_meta) = load_samples_with_meta(&data_dir.join("val.jsonl"))?;
    let (d_cal, cal_meta) = load_samples_with_meta(&data_dir.join("d_cal.jsonl"))?;
    let val_doms: Vec<u8> = val_meta.iter().map(|&(_, _, d)| d).collect();
    let cal_doms: Vec<u8> = cal_meta.iter().map(|&(_, _, d)| d).collect();
    let (ckpt, report) = smcts_jepa::neural_train::train_and_calibrate_phase1a(
        &train,
        &train_meta,
        &val,
        &val_doms,
        &d_cal,
        &cal_doms,
        &cfg,
        &opts,
    )?;
    if let Some(p) = ckpt_out.parent()
        && !p.as_os_str().is_empty()
    {
        fs::create_dir_all(p).map_err(|e| format!("create dir: {e}"))?;
    }
    fs::write(
        &ckpt_out,
        serde_json::to_string(&ckpt).map_err(|e| format!("serialize ckpt: {e}"))?,
    )
    .map_err(|e| format!("write ckpt: {e}"))?;
    let rjson = serde_json::to_string_pretty(&report).map_err(|e| format!("serialize rep: {e}"))?;
    if let Some(p) = report_out.parent()
        && !p.as_os_str().is_empty()
    {
        fs::create_dir_all(p).map_err(|e| format!("create report dir: {e}"))?;
    }
    fs::write(&report_out, &rjson).map_err(|e| format!("write report: {e}"))?;
    println!("{rjson}");
    Ok(())
}

#[cfg(not(feature = "neural-burn"))]
pub fn cmd_train_jepa(_args: &[String]) -> Result<(), String> {
    Err(
        "train-jepa requires building with `--features neural-burn` or `--features neural-cuda`"
            .to_string(),
    )
}
