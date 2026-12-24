use crate::config::{ExecMode, TargetAnchorMode, TaskKind, ZendoPlannerMode};
use crate::neural_guided::PlannerOptions;
use crate::neural_schedule::{parse_arms_csv, parse_tasks_csv};
use smcts_jepa::CoreMode;
use std::path::PathBuf;

pub struct NeuralPilotArgs {
    pub ckpt_path: PathBuf,
    pub ensemble_paths: Vec<PathBuf>,
    pub out_dir: PathBuf,
    pub live_dir: Option<PathBuf>,
    pub spindle_socket: Option<PathBuf>,
    pub seeds: usize,
    pub base_seed: u64,
    pub max_budget: u32,
    pub use_cuda: bool,
    pub include_controls: bool,
    pub denoiser_weight: f32,
    pub disagreement_threshold: f32,
    pub target_anchor: TargetAnchorMode,
    pub core_mode: CoreMode,
    pub cem_horizon: usize,
    pub potential_shaping: bool,
    pub exec_mode: ExecMode,
    pub zendo_planner: ZendoPlannerMode,
    pub value_weight: f32,
    pub policy_weight: f32,
    pub feas_log_weight: f32,
    pub planner: PlannerOptions,
    pub tasks: Vec<TaskKind>,
    pub arms: Vec<String>,
}

pub fn parse_neural_pilot_args(args: &[String]) -> Result<NeuralPilotArgs, String> {
    let mut parsed = NeuralPilotArgs {
        ckpt_path: PathBuf::from("runs/phase1-ckpt/smcts-jepa.ckpt.json"),
        ensemble_paths: Vec::new(),
        out_dir: PathBuf::from("runs/phase1a-neural-pilot"),
        live_dir: None,
        spindle_socket: None,
        seeds: 6,
        base_seed: 0,
        max_budget: 256,
        use_cuda: false,
        include_controls: false,
        denoiser_weight: 0.0,
        disagreement_threshold: 0.0,
        target_anchor: TargetAnchorMode::Subgoal,
        core_mode: CoreMode::Isolated,
        cem_horizon: 0,
        potential_shaping: false,
        exec_mode: ExecMode::OpenLoop,
        zendo_planner: ZendoPlannerMode::Cem,
        value_weight: 0.0,
        policy_weight: 0.0,
        feas_log_weight: 0.0,
        planner: PlannerOptions::default(),
        tasks: Vec::new(),
        arms: Vec::new(),
    };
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
            "--ckpt" => parsed.ckpt_path = PathBuf::from(next_v(&mut i)?),
            "--ensemble-ckpts" => {
                let raw = next_v(&mut i)?;
                parsed.ensemble_paths = raw
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(PathBuf::from)
                    .collect();
            }
            "--out" => parsed.out_dir = PathBuf::from(next_v(&mut i)?),
            "--live-dir" => parsed.live_dir = Some(PathBuf::from(next_v(&mut i)?)),
            "--spindle-socket" => parsed.spindle_socket = Some(PathBuf::from(next_v(&mut i)?)),
            "--seeds" => parsed.seeds = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?,
            "--base-seed" => {
                parsed.base_seed = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--max-budget" => {
                parsed.max_budget = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--cuda" => parsed.use_cuda = true,
            "--cpu" => parsed.use_cuda = false,
            "--controls" => parsed.include_controls = true,
            "--denoiser-weight" => {
                parsed.denoiser_weight = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--disagreement-threshold" => {
                parsed.disagreement_threshold =
                    next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--target-anchor" => {
                let v = next_v(&mut i)?;
                parsed.target_anchor = TargetAnchorMode::parse(&v)
                    .ok_or_else(|| format!("invalid --target-anchor: {v}"))?;
            }
            "--core-mode" => {
                let v = next_v(&mut i)?;
                parsed.core_mode =
                    CoreMode::parse(&v).ok_or_else(|| format!("invalid --core-mode: {v}"))?;
            }
            "--cem-horizon" => {
                parsed.cem_horizon = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--potential-shaping" => parsed.potential_shaping = true,
            "--exec-mode" => {
                let v = next_v(&mut i)?;
                parsed.exec_mode =
                    ExecMode::parse(&v).ok_or_else(|| format!("invalid --exec-mode: {v}"))?;
            }
            "--zendo-planner" => {
                let v = next_v(&mut i)?;
                parsed.zendo_planner = ZendoPlannerMode::parse(&v)
                    .ok_or_else(|| format!("invalid --zendo-planner: {v}"))?;
            }
            "--value-weight" => {
                parsed.value_weight = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--policy-weight" => {
                parsed.policy_weight = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--feas-log-weight" => {
                parsed.feas_log_weight = next_v(&mut i)?.parse().map_err(|e| format!("{e}"))?;
            }
            "--planner" => {
                let v = next_v(&mut i)?;
                parsed.planner = PlannerOptions::parse(&v).ok_or_else(|| {
                    format!("invalid --planner: {v} (cem|policy|guided[:prior[:noise]])")
                })?;
            }
            "--tasks" => parsed.tasks = parse_tasks_csv(&next_v(&mut i)?)?,
            "--arms" => parsed.arms = parse_arms_csv(&next_v(&mut i)?)?,
            other => return Err(format!("unknown flag for neural-pilot: {other}")),
        }
        i += 1;
    }
    Ok(parsed)
}
