use smcts_jepa::{CoreMode, DomainFilter};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct TrainJepaArgs {
    pub data_dir: PathBuf,
    pub ckpt_out: PathBuf,
    pub report_out: PathBuf,
    pub epochs: usize,
    pub batch_size: usize,
    pub hidden_dim: usize,
    pub lr: f64,
    pub seed: u64,
    pub rollout_horizon: usize,
    pub input_noise_std: f32,
    pub input_noise_mix: f32,
    pub lambda_denoiser: f32,
    pub lambda_radial_tail: f32,
    pub progress_boost: f32,
    pub policy_rare_boost: f32,
    pub domain_filter: DomainFilter,
    pub core_mode: CoreMode,
    pub train_seeds: usize,
    pub val_seeds: usize,
    pub cal_seeds: usize,
    pub use_cuda: bool,
    pub harvest_if_missing: bool,
    pub rebalance: bool,
    pub rich_obs: bool,
    pub action_rf: bool,
    pub film_norm: bool,
    pub bce_feas: bool,
    pub neg_feas_weight: f32,
    pub lambda_value: f32,
    pub lambda_policy: f32,
    pub lambda_moment: f32,
    pub ema_decay: f32,
    pub cosine_lr: bool,
    pub grad_clip: f32,
    pub rollout_batch: usize,
    pub max_train_records: Option<usize>,
}

impl Default for TrainJepaArgs {
    fn default() -> Self {
        Self {
            data_dir: PathBuf::from("/data/tmp/smcts-p1a-data"),
            ckpt_out: PathBuf::from("/data/tmp/smcts-jepa.ckpt.json"),
            report_out: PathBuf::from("/data/tmp/smcts-train-report.json"),
            epochs: 25,
            batch_size: 256,
            hidden_dim: 512,
            lr: 1.5e-3,
            seed: 2026,
            rollout_horizon: 1,
            input_noise_std: 0.0,
            input_noise_mix: 0.0,
            lambda_denoiser: 0.10,
            lambda_radial_tail: 0.05,
            progress_boost: 0.0,
            policy_rare_boost: 0.0,
            domain_filter: DomainFilter::All,
            core_mode: CoreMode::Isolated,
            train_seeds: 80,
            val_seeds: 16,
            cal_seeds: 32,
            use_cuda: true,
            harvest_if_missing: false,
            rebalance: false,
            rich_obs: false,
            action_rf: false,
            film_norm: false,
            bce_feas: false,
            neg_feas_weight: 1.0,
            lambda_value: 0.0,
            lambda_policy: 0.0,
            lambda_moment: 0.0,
            ema_decay: 0.0,
            cosine_lr: false,
            grad_clip: 0.0,
            rollout_batch: 0,
            max_train_records: None,
        }
    }
}

pub fn parse_train_jepa_args(args: &[String]) -> Result<TrainJepaArgs, String> {
    let mut p = TrainJepaArgs::default();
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
            "--data-dir" => p.data_dir = PathBuf::from(next_v(&mut i)?),
            "--out" => p.ckpt_out = PathBuf::from(next_v(&mut i)?),
            "--report" => p.report_out = PathBuf::from(next_v(&mut i)?),
            "--epochs" => p.epochs = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--batch-size" => p.batch_size = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--hidden" => p.hidden_dim = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--lr" => p.lr = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--seed" => p.seed = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--rollout-horizon" => {
                p.rollout_horizon = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--input-noise" => {
                p.input_noise_std = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--input-noise-mix" => {
                p.input_noise_mix = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--denoiser-weight" => {
                p.lambda_denoiser = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--radial-tail-weight" => {
                p.lambda_radial_tail = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--progress-boost" => {
                let val: f32 = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
                if !val.is_finite() || val < 0.0 {
                    return Err(format!("invalid --progress-boost: {val}"));
                }
                p.progress_boost = val;
            }
            "--policy-rare-boost" => {
                let val: f32 = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
                if !val.is_finite() || val < 0.0 {
                    return Err(format!("invalid --policy-rare-boost: {val}"));
                }
                p.policy_rare_boost = val;
            }
            "--domain-filter" => {
                let v = next_v(&mut i)?;
                p.domain_filter = DomainFilter::parse(&v)
                    .ok_or_else(|| format!("invalid --domain-filter: {v}"))?;
            }
            "--core-mode" => {
                let v = next_v(&mut i)?;
                p.core_mode =
                    CoreMode::parse(&v).ok_or_else(|| format!("invalid --core-mode: {v}"))?;
            }
            "--train-seeds" => {
                p.train_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--val-seeds" => p.val_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--cal-seeds" => p.cal_seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--cuda" => p.use_cuda = true,
            "--cpu" => p.use_cuda = false,
            "--harvest-if-missing" => p.harvest_if_missing = true,
            "--rebalance-milestones" => p.rebalance = true,
            "--rich-obs" => p.rich_obs = true,
            "--action-rf" => p.action_rf = true,
            "--film-norm" => p.film_norm = true,
            "--bce-feas" => p.bce_feas = true,
            "--neg-feas-weight" => {
                p.neg_feas_weight = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--lambda-value" => {
                p.lambda_value = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--lambda-policy" => {
                p.lambda_policy = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--lambda-moment" => {
                p.lambda_moment = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--ema-decay" => p.ema_decay = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--cosine-lr" => p.cosine_lr = true,
            "--grad-clip" => p.grad_clip = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--rollout-batch" => {
                p.rollout_batch = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--max-train-records" => {
                p.max_train_records = Some(next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?);
            }
            other => return Err(format!("unknown flag for train-jepa: {other}")),
        }
        i += 1;
    }
    Ok(p)
}

#[cfg(feature = "neural-burn")]
pub fn cmd_train_jepa(args: &[String]) -> Result<(), String> {
    let p = parse_train_jepa_args(args)?;
    let cfg = smcts_jepa::neural_train::NeuralTrainConfig {
        epochs: p.epochs,
        batch_size: p.batch_size,
        hidden_dim: p.hidden_dim,
        lr: p.lr,
        seed: p.seed,
        use_cuda: p.use_cuda,
        ..smcts_jepa::neural_train::NeuralTrainConfig::default()
    };
    let opts = smcts_jepa::neural_train::Phase1aTrainOpts {
        rollout_horizon: p.rollout_horizon,
        input_noise_std: p.input_noise_std,
        input_noise_mix: p.input_noise_mix,
        lambda_denoiser: p.lambda_denoiser,
        lambda_radial_tail: p.lambda_radial_tail,
        core_mode: p.core_mode,
        progress_boost: p.progress_boost,
        policy_rare_boost: p.policy_rare_boost,
        domain_filter: p.domain_filter,
    };
    if p.harvest_if_missing && !p.data_dir.join("manifest.json").exists() {
        let _ = crate::harvest::run_harvest_with_rebalance(
            &crate::harvest::HarvestOptions {
                out_dir: p.data_dir.clone(),
                train_seeds: p.train_seeds,
                val_seeds: p.val_seeds,
                cal_seeds: p.cal_seeds,
                max_steps: 128,
                base_seed: 10_000,
            },
            p.rebalance,
        )?;
    }
    let (train, train_meta, train_seeds, tr_dim) =
        crate::harvest_bin::load_rich_split_from_dir(&p.data_dir, "train", p.max_train_records)?;
    let (val, val_meta, _, _) =
        crate::harvest_bin::load_rich_split_from_dir(&p.data_dir, "val", None)?;
    let (d_cal, cal_meta, _, _) =
        crate::harvest_bin::load_rich_split_from_dir(&p.data_dir, "d_cal", None)?;
    let val_doms: Vec<u8> = val_meta.iter().map(|&(_, _, d)| d).collect();
    let cal_doms: Vec<u8> = cal_meta.iter().map(|&(_, _, d)| d).collect();
    let input_dim = if p.rich_obs || tr_dim == smcts_jepa::RICH_OBS_INPUT_DIM {
        tr_dim
    } else {
        smcts_jepa::OBS_INPUT_DIM
    };
    let ext = smcts_jepa::neural_train::Phase1bTrainOpts {
        input_dim,
        use_action_rf: p.action_rf,
        use_film_norm: p.film_norm,
        use_bce_feas: p.bce_feas,
        neg_feas_weight: p.neg_feas_weight,
        lambda_value: p.lambda_value,
        lambda_policy: p.lambda_policy,
        lambda_moment: p.lambda_moment,
        ema_decay: p.ema_decay,
        cosine_lr: p.cosine_lr,
        grad_clip_norm: p.grad_clip,
        rollout_batch: p.rollout_batch,
    };
    let (ckpt, report) = smcts_jepa::neural_train::train_and_calibrate_rich(
        &train,
        &train_meta,
        &train_seeds,
        &val,
        &val_doms,
        &d_cal,
        &cal_doms,
        &cfg,
        &opts,
        &ext,
    )?;
    if let Some(par) = p.ckpt_out.parent()
        && !par.as_os_str().is_empty()
    {
        std::fs::create_dir_all(par).map_err(|e| format!("create dir: {e}"))?;
    }
    std::fs::write(
        &p.ckpt_out,
        serde_json::to_string(&ckpt).map_err(|e| format!("serialize ckpt: {e}"))?,
    )
    .map_err(|e| format!("write ckpt: {e}"))?;
    let rjson = serde_json::to_string_pretty(&report).map_err(|e| format!("serialize rep: {e}"))?;
    if let Some(par) = p.report_out.parent()
        && !par.as_os_str().is_empty()
    {
        std::fs::create_dir_all(par).map_err(|e| format!("create report dir: {e}"))?;
    }
    std::fs::write(&p.report_out, &rjson).map_err(|e| format!("write report: {e}"))?;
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
