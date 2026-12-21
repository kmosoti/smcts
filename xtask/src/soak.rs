use crate::verify::run_cargo;
use std::env;
use std::path::Path;

pub fn run(root: &Path) -> Result<(), String> {
    let cases = env::var("PROPTEST_CASES")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .map(|n| n.max(10_000))
        .unwrap_or(10_000)
        .to_string();
    run_cargo(
        root,
        &["test", "--workspace", "--locked"],
        &[("PROPTEST_CASES", &cases)],
    )?;
    run_cargo(
        root,
        &["test", "--release", "-p", "smcts-verifier", "--locked"],
        &[("PROPTEST_CASES", &cases)],
    )?;
    println!("soak: ok (PROPTEST_CASES={cases})");
    Ok(())
}
