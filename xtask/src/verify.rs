use crate::{arch, ledger, trust_boundary};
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

pub fn run(root: &Path) -> Result<(), String> {
    run_cargo(root, &["fmt", "--all", "--check"], &[])?;
    run_cargo(root, &["check", "--workspace", "--locked"], &[])?;
    run_cargo(
        root,
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
        &[],
    )?;
    run_cargo(root, &["test", "--workspace", "--locked"], &[])?;
    if env::var("SMCTS_SKIP_NEURAL_BURN").as_deref() != Ok("1") {
        run_cargo(
            root,
            &[
                "test",
                "-p",
                "smcts-jepa",
                "--features",
                "neural-burn",
                "--locked",
            ],
            &[],
        )?;
        run_cargo(
            root,
            &[
                "check",
                "-p",
                "smcts-harness",
                "--features",
                "neural-burn",
                "--locked",
            ],
            &[],
        )?;
    }
    arch::run(root)?;
    let base_ref = env::var("BASE_REF").ok().filter(|s| !s.is_empty());
    ledger::run(root, base_ref.as_deref())?;
    if let Some(ref base) = base_ref {
        trust_boundary::run(root, Some(base))?;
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
