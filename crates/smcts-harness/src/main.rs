use smcts_harness::config::{AblationConfig, EnvKind, RunSpec, TaskKind};
use smcts_harness::pilot::{PilotOptions, run_pilot, run_single};
use smcts_harness::report::{
    DEFAULT_N_BOOT, generate_report, load_records_from_dir, write_report_json,
};
use smcts_harness::telemetry::parse_epsilon_str;
use std::path::PathBuf;
use std::process;

fn next_arg(args: &[String], idx: &mut usize, flag: &str) -> Result<String, String> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn cmd_run(args: &[String]) -> Result<(), String> {
    let mut env: Option<EnvKind> = None;
    let mut task_str: Option<String> = None;
    let mut config: Option<AblationConfig> = None;
    let mut epsilon = None;
    let mut budget: Option<u32> = None;
    let mut seed: Option<u64> = None;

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
            other => return Err(format!("unknown flag for run: {other}")),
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
    let rec = run_single(spec)?;
    let out = serde_json::to_string(&rec).map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(())
}

fn cmd_pilot(args: &[String]) -> Result<(), String> {
    let mut out_dir: Option<PathBuf> = None;
    let mut seeds: usize = 6;
    let mut max_budget: u32 = 256;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => out_dir = Some(PathBuf::from(next_arg(args, &mut i, "--out")?)),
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
    let summary = run_pilot(&opts)?;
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

fn run_cli() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let Some(sub) = args.get(1).map(String::as_str) else {
        return Err("usage: smcts <run|pilot|report> [options]".to_string());
    };
    let rest = &args[2..];
    match sub {
        "run" => cmd_run(rest),
        "pilot" => cmd_pilot(rest),
        "report" => cmd_report(rest),
        other => Err(format!(
            "unknown subcommand `{other}`; expected run|pilot|report"
        )),
    }
}

fn main() {
    if let Err(err) = run_cli() {
        eprintln!("smcts error: {err}");
        process::exit(1);
    }
}
