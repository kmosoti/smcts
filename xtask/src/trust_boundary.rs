use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Domain {
    Specification,
    Verifier,
    Implementation,
    Neutral,
}

struct EscapeHatchRule {
    pattern: String,
    unless_line_contains: Vec<String>,
}

fn match_pattern(pat: &str, path: &str) -> bool {
    if let Some(dir_pat) = pat.strip_suffix('/') {
        let p_segs: Vec<&str> = dir_pat.split('/').collect();
        let f_segs: Vec<&str> = path.split('/').collect();
        if f_segs.len() <= p_segs.len() {
            return false;
        }
        return p_segs
            .iter()
            .zip(f_segs.iter())
            .all(|(p, f)| *p == "*" || p == f);
    }
    let p_segs: Vec<&str> = pat.split('/').collect();
    let f_segs: Vec<&str> = path.split('/').collect();
    if p_segs.len() != f_segs.len() {
        return false;
    }
    p_segs
        .iter()
        .zip(f_segs.iter())
        .all(|(p, f)| *p == "*" || p == f)
}

fn parse_list(toml: &str, section: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_sec = false;
    let mut in_arr = false;
    for raw in toml.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_sec = line == section;
            in_arr = false;
            continue;
        }
        if !in_sec || line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with("paths") || line.starts_with("exempt") {
            in_arr = true;
        }
        if in_arr {
            for part in line.split('"').skip(1).step_by(2) {
                out.push(part.to_string());
            }
            if line.contains(']') {
                in_arr = false;
            }
        }
    }
    out
}

fn parse_escape_rules(toml: &str) -> Vec<EscapeHatchRule> {
    let mut out = Vec::new();
    let mut current: Option<EscapeHatchRule> = None;
    for raw in toml.lines() {
        let line = raw.trim();
        if line == "[[escape_hatch]]" {
            if let Some(rule) = current.take() {
                out.push(rule);
            }
            current = Some(EscapeHatchRule {
                pattern: String::new(),
                unless_line_contains: Vec::new(),
            });
            continue;
        }
        if line.starts_with('[') {
            if let Some(rule) = current.take() {
                out.push(rule);
            }
            continue;
        }
        if let Some(rule) = current.as_mut() {
            if line.starts_with("pattern")
                && let Some(val) = line.split('"').nth(1)
            {
                rule.pattern = val.to_string();
            } else if line.starts_with("unless_line_contains") {
                for part in line.split('"').skip(1).step_by(2) {
                    rule.unless_line_contains.push(part.to_string());
                }
            }
        }
    }
    if let Some(rule) = current {
        out.push(rule);
    }
    out
}

fn git_output(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git {:?}: {e}", args))?;
    if !out.status.success() {
        return Err(format!(
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn run(root: &Path, base: Option<&str>) -> Result<(), String> {
    let policy_path = root.join("verification/trust-boundary.toml");
    let policy = fs::read_to_string(&policy_path).map_err(|e| e.to_string())?;
    let spec_paths = parse_list(&policy, "[protected.specification]");
    let ver_paths = parse_list(&policy, "[protected.verifier]");
    let impl_paths = parse_list(&policy, "[implementation]");
    let exempt_paths = parse_list(&policy, "[scan]");
    let escape_rules = parse_escape_rules(&policy);

    let classify = |p: &str| -> Domain {
        if spec_paths.iter().any(|pat| match_pattern(pat, p)) {
            Domain::Specification
        } else if ver_paths.iter().any(|pat| match_pattern(pat, p)) {
            Domain::Verifier
        } else if impl_paths.iter().any(|pat| match_pattern(pat, p)) {
            Domain::Implementation
        } else {
            Domain::Neutral
        }
    };

    let range = match base {
        Some(b) if !b.is_empty() && b != "0000000000000000000000000000000000000000" => {
            format!("{b}..HEAD")
        }
        _ => "HEAD".to_string(),
    };
    let commits_raw = git_output(root, &["rev-list", "--reverse", &range])?;
    let mut checked = 0usize;
    for sha in commits_raw.lines().filter(|l| !l.trim().is_empty()) {
        checked += 1;
        let msg = git_output(root, &["log", "-1", "--format=%B", sha])?;
        let files_raw = git_output(
            root,
            &[
                "diff-tree",
                "--root",
                "--no-commit-id",
                "--name-only",
                "-r",
                sha,
            ],
        )?;
        let mut has_spec = false;
        let mut has_ver = false;
        let mut has_impl = false;
        for f in files_raw.lines().filter(|l| !l.trim().is_empty()) {
            match classify(f) {
                Domain::Specification => has_spec = true,
                Domain::Verifier => has_ver = true,
                Domain::Implementation => has_impl = true,
                Domain::Neutral => {}
            }
        }
        let oracle_count = usize::from(has_spec) + usize::from(has_ver);
        if oracle_count > 1 || (oracle_count == 1 && has_impl) {
            return Err(format!(
                "MIXED [mixed-oracle-and-implementation]: commit {sha} mixes domains (spec={has_spec}, ver={has_ver}, impl={has_impl})"
            ));
        }
        let trailer = msg
            .lines()
            .find_map(|l| l.trim().strip_prefix("Trust-Boundary:"))
            .map(str::trim);
        if has_spec && trailer != Some("specification") {
            return Err(format!(
                "UNDECLARED [undeclared-oracle-change]: commit {sha} touches specification without `Trust-Boundary: specification`"
            ));
        }
        if has_ver && trailer != Some("verifier") {
            return Err(format!(
                "UNDECLARED [undeclared-oracle-change]: commit {sha} touches verifier without `Trust-Boundary: verifier`"
            ));
        }

        let diff = git_output(root, &["show", "--format=", "--unified=0", sha])?;
        let mut cur_file = String::new();
        for line in diff.lines() {
            if let Some(rest) = line.strip_prefix("+++ b/") {
                cur_file = rest.to_string();
                continue;
            }
            if !line.starts_with('+') || line.starts_with("+++") {
                continue;
            }
            if exempt_paths.iter().any(|pat| match_pattern(pat, &cur_file))
                || cur_file.ends_with(".md")
            {
                continue;
            }
            if !matches!(
                classify(&cur_file),
                Domain::Implementation | Domain::Verifier
            ) {
                continue;
            }
            let added = &line[1..];
            for rule in &escape_rules {
                if !rule.pattern.is_empty()
                    && added.contains(rule.pattern.as_str())
                    && !rule
                        .unless_line_contains
                        .iter()
                        .any(|ok| added.contains(ok.as_str()))
                    && trailer != Some("escape-hatch")
                {
                    return Err(format!(
                        "ESCAPE [undeclared-escape-hatch]: commit {sha} adds `{}` in {cur_file} without `Trust-Boundary: escape-hatch`",
                        rule.pattern
                    ));
                }
            }
        }
    }
    println!("check-trust-boundary: ok ({checked} commit(s) checked)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::match_pattern;

    #[test]
    fn segment_glob_matches_crate_toml_and_tests() {
        assert!(match_pattern(
            "crates/*/Cargo.toml",
            "crates/smcts-core/Cargo.toml"
        ));
        assert!(match_pattern(
            "crates/*/tests/",
            "crates/smcts-core/tests/varisat_oracle.rs"
        ));
        assert!(match_pattern(
            "crates/*/src/",
            "crates/smcts-core/src/lib.rs"
        ));
        assert!(!match_pattern(
            "crates/*/tests/",
            "crates/smcts-core/src/lib.rs"
        ));
    }
}
