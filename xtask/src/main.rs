mod arch;
mod discoveries;
mod ledger;
mod ledger_git;
mod soak;
mod trust_boundary;
mod verify;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits at workspace root")
        .to_path_buf()
}

fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].as_str())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = workspace_root();
    match args.first().map(String::as_str) {
        Some("arch") => arch::run(&root),
        Some("ledger-check") => ledger::run(&root, flag_value(&args, "--base")),
        Some("discoveries") => discoveries::run(&root, flag_value(&args, "--base")),
        Some("check-trust-boundary") => trust_boundary::run(&root, flag_value(&args, "--base")),
        Some("verify-slice") => {
            arch::run(&root)?;
            ledger::run(&root, flag_value(&args, "--base"))?;
            trust_boundary::run(&root, flag_value(&args, "--base"))
        }
        Some("verify") => verify::run(&root),
        Some("policy") => verify::run_policy(&root),
        Some("test") => verify::run_test(&root),
        Some("neural") => verify::run_neural(&root),
        Some("world") => verify::run_world(&root),
        Some("ci") => verify::run_ci(&root),
        Some("soak") => soak::run(&root),
        _ => Err(
            "usage: xtask <arch|ledger-check|discoveries|check-trust-boundary|verify-slice|verify|policy|test|neural|world|ci|soak>"
                .to_string(),
        ),
    }
}

fn main() -> ExitCode {
    if let Err(err) = run() {
        eprintln!("xtask error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
