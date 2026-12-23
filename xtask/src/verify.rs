use crate::{arch, discoveries, ledger, trust_boundary};
use std::env;
use std::path::Path;
use std::process::Command;

pub fn run_cargo(root: &Path, args: &[&str], extra_env: &[(&str, &str)]) -> Result<(), String> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let mut cmd = Command::new(cargo);
    cmd.args(args).current_dir(root);
    for &(k, v) in extra_env {
        cmd.env(k, v);
    }
    let status = cmd.status().map_err(|e| format!("cargo {:?}: {e}", args))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {:?} exited with {status}", args))
    }
}

/// Formatting, architecture, ledger, discovery register, and per-commit trust-boundary rules. Needs no build of the
/// workspace crates.
pub fn run_policy(root: &Path) -> Result<(), String> {
    run_cargo(root, &["fmt", "--all", "--check"], &[])?;
    arch::run(root)?;
    let base_ref = env::var("BASE_REF").ok().filter(|s| !s.is_empty());
    ledger::run(root, base_ref.as_deref())?;
    discoveries::run(root, base_ref.as_deref())?;
    if let Some(ref base) = base_ref {
        trust_boundary::run(root, Some(base))?;
    }
    Ok(())
}

/// Lints and tests with default features. Clippy also performs every check `cargo check` does.
pub fn run_test(root: &Path) -> Result<(), String> {
    let clippy = ["clippy", "--workspace", "--all-targets", "--locked"];
    run_cargo(
        root,
        &[&clippy[..], &["--", "-D", "warnings"]].concat(),
        &[],
    )?;
    run_cargo(root, &["test", "--workspace", "--locked"], &[])
}

/// Lints and tests of the code behind the `neural-burn` feature.
pub fn run_neural(root: &Path) -> Result<(), String> {
    let feature = ["--features", "smcts-harness/neural-burn", "--locked"];
    let packages = ["-p", "smcts-jepa", "-p", "smcts-harness"];
    let clippy = [&["clippy", "--all-targets"], &packages[..], &feature[..]].concat();
    run_cargo(
        root,
        &[&clippy[..], &["--", "-D", "warnings"]].concat(),
        &[],
    )?;
    let test = ["test", "-p", "smcts-jepa", "--features", "neural-burn"];
    run_cargo(root, &[&test[..], &["--locked"]].concat(), &[])
}

/// The Meadow shared world: a workspace of its own, so the root commands do not cover it. Its
/// tests replay recorded results, which needs an optimised build.
pub fn run_world(root: &Path) -> Result<(), String> {
    let dir = root.join("spikes/meadow");
    run_cargo(&dir, &["fmt", "--check"], &[])?;
    let clippy = ["clippy", "--release", "--all-targets", "--locked"];
    run_cargo(
        &dir,
        &[&clippy[..], &["--", "-D", "warnings"]].concat(),
        &[],
    )?;
    run_cargo(&dir, &["test", "--release", "--locked"], &[])?;
    // The neural pilot must keep compiling against the current model code.
    let pilot = ["clippy", "--release", "--features", "instinct", "--locked"];
    run_cargo(&dir, &[&pilot[..], &["--", "-D", "warnings"]].concat(), &[])
}

pub fn run(root: &Path) -> Result<(), String> {
    run_policy(root)?;
    run_test(root)?;
    run_world(root)?;
    if env::var("SMCTS_SKIP_NEURAL_BURN").as_deref() != Ok("1") {
        run_neural(root)?;
    }
    Ok(())
}

pub fn run_ci(root: &Path) -> Result<(), String> {
    run(root)?;
    let base = env::var("BASE_REF").ok().filter(|s| !s.is_empty());
    if base.is_none() {
        trust_boundary::run(root, None)?;
    }
    Ok(())
}
