use smcts_harness::config::{AblationConfig, EnvKind, RunSpec, TaskKind};
use smcts_harness::harvest::{parse_harvest_args_ext, run_harvest_with_rebalance};
use smcts_harness::harvest_rich::{RichHarvestOptions, run_harvest_rich_with_dagger};
use smcts_harness::metamath::cli::cmd_metamath;
use smcts_harness::neural_cli::{cmd_neural_pilot, cmd_train_jepa};
use smcts_harness::pilot::{PilotOptions, run_pilot_with_options, run_single_with_spindle};
use smcts_harness::report::{
    DEFAULT_N_BOOT, generate_report, load_records_from_dir, write_report_json,
};
use smcts_harness::telemetry::parse_epsilon_str;
use smcts_harness::watch_server::{LiveEpisodeArgs, WatchConfig, start_watch_server_with_spindle};
use std::path::PathBuf;
use std::process;

fn next_arg(args: &[String], idx: &mut usize, flag: &str) -> Result<String, String> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn parse_run_spec(
    args: &[String],
    allow_live_dir: bool,
) -> Result<(RunSpec, Option<PathBuf>, u64, Option<PathBuf>), String> {
    let mut env: Option<EnvKind> = None;
    let mut task_str: Option<String> = None;
    let mut config: Option<AblationConfig> = None;
    let mut epsilon = None;
    let mut budget: Option<u32> = None;
    let mut seed: Option<u64> = None;
    let mut live_dir: Option<PathBuf> = None;
    let mut spindle_socket: Option<PathBuf> = None;
    let mut delay_ms: u64 = 0;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--env" => {
                let v = next_arg(args, &mut i, "--env")?;
                env = Some(EnvKind::parse(&v).ok_or_else(|| format!("invalid --env: {v}"))?);
            }
            "--task" => task_str = Some(next_arg(args, &mut i, "--task")?),
            "--config" => {
                let v = next_arg(args, &mut i, "--config")?;
                config = Some(
                    AblationConfig::parse(&v).ok_or_else(|| format!("invalid --config: {v}"))?,
                );
            }
            "--epsilon" => {
                let v = next_arg(args, &mut i, "--epsilon")?;
                epsilon =
                    Some(parse_epsilon_str(&v).ok_or_else(|| format!("invalid --epsilon: {v}"))?);
            }
            "--budget" => {
                let v = next_arg(args, &mut i, "--budget")?;
                let b: u32 = v.parse().map_err(|_| format!("invalid --budget: {v}"))?;
                if !matches!(b, 64 | 128 | 256) {
                    return Err(format!("--budget must be 64, 128, or 256 (got {b})"));
                }
                budget = Some(b);
            }
            "--seed" => {
                let v = next_arg(args, &mut i, "--seed")?;
                seed = Some(v.parse().map_err(|_| format!("invalid --seed: {v}"))?);
            }
            "--live-dir" if allow_live_dir => {
                live_dir = Some(PathBuf::from(next_arg(args, &mut i, "--live-dir")?));
            }
            "--spindle-socket" => {
                spindle_socket = Some(PathBuf::from(next_arg(args, &mut i, "--spindle-socket")?));
            }
            "--delay-ms" => {
                let v = next_arg(args, &mut i, "--delay-ms")?;
                delay_ms = v.parse().map_err(|_| format!("invalid --delay-ms: {v}"))?;
            }
            other => return Err(format!("unknown flag: {other}")),
        }
        i += 1;
    }

    let env = env.ok_or("missing --env <crafter|zendo>")?;
    let task = match task_str {
        Some(ts) => TaskKind::parse(env, &ts)
            .ok_or_else(|| format!("invalid --task {ts} for {}", env.as_str()))?,
        None => TaskKind::default_for(env),
    };
    let spec = RunSpec {
        task,
        config: config.ok_or("missing --config <B0..D2>")?,
        epsilon: epsilon.ok_or("missing --epsilon <0|0.01|0.03|0.1>")?,
        budget: budget.ok_or("missing --budget <64|128|256>")?,
        seed: seed.ok_or("missing --seed <u64>")?,
    };
    Ok((spec, live_dir, delay_ms, spindle_socket))
}

fn cmd_run(args: &[String]) -> Result<(), String> {
    let (spec, live_dir, delay_ms, spindle_socket) = parse_run_spec(args, true)?;
    let rec = run_single_with_spindle(
        spec,
        live_dir.as_deref(),
        delay_ms,
        spindle_socket.as_deref(),
    )?;
    let out = serde_json::to_string(&rec).map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(())
}

fn cmd_pilot(args: &[String]) -> Result<(), String> {
    let mut out_dir: Option<PathBuf> = None;
    let mut live_dir: Option<PathBuf> = None;
    let mut spindle_socket: Option<PathBuf> = None;
    let mut resume = false;
    let mut seeds: usize = 6;
    let mut max_budget: u32 = 256;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => out_dir = Some(PathBuf::from(next_arg(args, &mut i, "--out")?)),
            "--live-dir" => live_dir = Some(PathBuf::from(next_arg(args, &mut i, "--live-dir")?)),
            "--spindle-socket" => {
                spindle_socket = Some(PathBuf::from(next_arg(args, &mut i, "--spindle-socket")?));
            }
            "--resume" => resume = true,
            "--seeds" => {
                let v = next_arg(args, &mut i, "--seeds")?;
                seeds = v.parse().map_err(|_| format!("invalid --seeds: {v}"))?;
            }
            "--max-budget" => {
                let v = next_arg(args, &mut i, "--max-budget")?;
                let b: u32 = v
                    .parse()
                    .map_err(|_| format!("invalid --max-budget: {v}"))?;
                if !matches!(b, 64 | 128 | 256) {
                    return Err(format!("--max-budget must be 64, 128, or 256 (got {b})"));
                }
                max_budget = b;
            }
            other => return Err(format!("unknown flag for pilot: {other}")),
        }
        i += 1;
    }

    let opts = PilotOptions {
        out_dir: out_dir.ok_or("missing --out <dir>")?,
        seeds,
        max_budget,
    };
    let summary = run_pilot_with_options(
        &opts,
        live_dir.as_deref(),
        resume,
        spindle_socket.as_deref(),
    )?;
    let out = serde_json::to_string(&summary).map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(())
}

fn cmd_report(args: &[String]) -> Result<(), String> {
    let mut in_dir: Option<PathBuf> = None;
    let mut out_file: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--in" => in_dir = Some(PathBuf::from(next_arg(args, &mut i, "--in")?)),
            "--out" => out_file = Some(PathBuf::from(next_arg(args, &mut i, "--out")?)),
            other => return Err(format!("unknown flag for report: {other}")),
        }
        i += 1;
    }

    let in_dir = in_dir.ok_or("missing --in <dir>")?;
    let out_file = out_file.ok_or("missing --out <report.json>")?;
    let records = load_records_from_dir(&in_dir)?;
    let report = generate_report(&records, DEFAULT_N_BOOT, 0x5EED_B007);
    write_report_json(&out_file, &report)?;
    let summary = serde_json::to_string(&report).map_err(|e| e.to_string())?;
    println!("{summary}");
    Ok(())
}

fn cmd_watch(args: &[String]) -> Result<(), String> {
    let mut web = false;
    let mut live = false;
    let mut watch_path: Option<PathBuf> = None;
    let mut spindle_socket: Option<PathBuf> = None;
    let mut port: u16 = 7878;
    let mut fps: u32 = 30;
    let mut run_args: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--web" => web = true,
            "--live" => live = true,
            "--watch" => watch_path = Some(PathBuf::from(next_arg(args, &mut i, "--watch")?)),
            "--spindle-socket" => {
                spindle_socket = Some(PathBuf::from(next_arg(args, &mut i, "--spindle-socket")?));
            }
            "--port" => {
                let v = next_arg(args, &mut i, "--port")?;
                port = v.parse().map_err(|_| format!("invalid --port: {v}"))?;
            }
            "--fps" => {
                let v = next_arg(args, &mut i, "--fps")?;
                fps = v.parse().map_err(|_| format!("invalid --fps: {v}"))?;
            }
            other => {
                run_args.push(other.to_string());
                if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                    i += 1;
                    run_args.push(args[i].clone());
                }
            }
        }
        i += 1;
    }

    if !web && !live {
        return Err("watch requires --web or --live".to_string());
    }
    let live_episode = if live {
        let (spec, _, delay_ms, run_sock) = parse_run_spec(&run_args, false)?;
        if spindle_socket.is_none() {
            spindle_socket = run_sock;
        }
        let delay = if delay_ms == 0 { 40 } else { delay_ms };
        Some(LiveEpisodeArgs {
            spec,
            step_delay_ms: delay,
        })
    } else {
        None
    };

    let watch_path = watch_path.unwrap_or_else(|| PathBuf::from("runs/live"));
    let handle = start_watch_server_with_spindle(
        WatchConfig {
            watch_path,
            port,
            fps,
            live_episode,
        },
        spindle_socket,
    )?;
    println!("smcts watch listening on http://{}", handle.addr);
    handle.run_until_done();
    Ok(())
}

fn cmd_harvest(args: &[String]) -> Result<(), String> {
    let mut base_args: Vec<String> = Vec::new();
    let mut binary_fmt = false;
    let mut contrastive = false;
    let mut workers = 1usize;
    let mut dagger_ckpt: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                let fmt = next_arg(args, &mut i, "--format")?;
                match fmt.trim().to_ascii_lowercase().as_str() {
                    "bin" | "binary" => binary_fmt = true,
                    "jsonl" => binary_fmt = false,
                    other => return Err(format!("invalid --format: {other} (expected bin|jsonl)")),
                }
            }
            "--contrastive-negatives" => contrastive = true,
            "--workers" => {
                let w = next_arg(args, &mut i, "--workers")?;
                workers = w.parse().map_err(|_| format!("invalid --workers: {w}"))?;
            }
            "--dagger-ckpt" => {
                dagger_ckpt = Some(PathBuf::from(next_arg(args, &mut i, "--dagger-ckpt")?));
            }
            other => {
                base_args.push(other.to_string());
                if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                    i += 1;
                    base_args.push(args[i].clone());
                }
            }
        }
        i += 1;
    }
    let (opts, rebalance) = parse_harvest_args_ext(&base_args)?;
    let manifest = if binary_fmt {
        run_harvest_rich_with_dagger(
            &RichHarvestOptions {
                base: opts,
                curriculum_prefixes: rebalance,
                contrastive_negatives: contrastive,
                workers: workers.max(1),
            },
            dagger_ckpt.as_deref(),
        )?
    } else {
        run_harvest_with_rebalance(&opts, rebalance)?
    };
    let out = serde_json::to_string(&manifest).map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(())
}

fn run_cli() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let Some(sub) = args.get(1).map(String::as_str) else {
        return Err("usage: smcts <run|pilot|report|watch|harvest|train-jepa|neural-pilot|metamath> [options]".to_string());
    };
    let rest = &args[2..];
    match sub {
        "run" => cmd_run(rest),
        "pilot" => cmd_pilot(rest),
        "report" => cmd_report(rest),
        "watch" => cmd_watch(rest),
        "harvest" => cmd_harvest(rest),
        "train-jepa" => cmd_train_jepa(rest),
        "neural-pilot" => cmd_neural_pilot(rest),
        "metamath" => cmd_metamath(rest),
        other => Err(format!(
            "unknown subcommand `{other}`; expected run|pilot|report|watch|harvest|train-jepa|neural-pilot|metamath"
        )),
    }
}

fn main() {
    if let Err(err) = run_cli() {
        eprintln!("smcts error: {err}");
        process::exit(1);
    }
}
