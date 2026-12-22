use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

const LEDGER_REL: &str = "docs/experiments/ledger.jsonl";
const EXPECTED_SCHEMA: &str = "smcts.experiment_ledger.v1";
const VALID_STATUSES: &[&str] = &["passed", "failed", "not_run", "skipped", "inconclusive"];

fn is_lower_hex(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn check_json_object_balance(line: &str) -> Result<(), String> {
    let bytes = line.as_bytes();
    if bytes.first() != Some(&b'{') || bytes.last() != Some(&b'}') {
        return Err(
            "line must be a single JSON object starting with `{` and ending with `}`".into(),
        );
    }
    let mut in_str = false;
    let mut escape = false;
    let mut braces = 0i32;
    let mut brackets = 0i32;
    for &b in bytes {
        if in_str {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'{' => braces += 1,
            b'}' => {
                braces -= 1;
                if braces < 0 {
                    return Err("unbalanced `}` in JSON object".into());
                }
            }
            b'[' => brackets += 1,
            b']' => {
                brackets -= 1;
                if brackets < 0 {
                    return Err("unbalanced `]` in JSON object".into());
                }
            }
            _ => {}
        }
    }
    if in_str || braces != 0 || brackets != 0 {
        return Err("unclosed string, brace, or bracket in JSON object".into());
    }
    Ok(())
}

fn extract_all_string_values<'a>(line: &'a str, key: &str) -> Vec<&'a str> {
    let needle = format!("\"{key}\":\"");
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while let Some(pos) = line[cursor..].find(&needle) {
        let val_start = cursor + pos + needle.len();
        let rest = &line[val_start..];
        let mut escape = false;
        let mut end = None;
        for (i, b) in rest.bytes().enumerate() {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'"' {
                end = Some(i);
                break;
            }
        }
        if let Some(len) = end {
            out.push(&rest[..len]);
            cursor = val_start + len + 1;
        } else {
            break;
        }
    }
    out
}

fn is_valid_run_id(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() == 18
        && &b[0..4] == b"EXP-"
        && b[4..8].iter().all(u8::is_ascii_digit)
        && b[8] == b'-'
        && b[9..11].iter().all(u8::is_ascii_digit)
        && b[11] == b'-'
        && b[12..14].iter().all(u8::is_ascii_digit)
        && b[14] == b'-'
        && b[15..18].iter().all(u8::is_ascii_digit)
}

pub fn validate_ledger_contents(current: &str, base: Option<&str>) -> Result<usize, String> {
    let cur_lines: Vec<&str> = current
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if cur_lines.is_empty() {
        return Err(format!("{LEDGER_REL} must contain at least one run record"));
    }

    if let Some(base_text) = base {
        let base_lines: Vec<&str> = base_text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if cur_lines.len() < base_lines.len() {
            return Err(format!(
                "APPEND-ONLY VIOLATION: {LEDGER_REL} shrank from {} to {} records",
                base_lines.len(),
                cur_lines.len()
            ));
        }
        for (idx, (&b_line, &c_line)) in base_lines.iter().zip(cur_lines.iter()).enumerate() {
            if b_line != c_line {
                return Err(format!(
                    "APPEND-ONLY VIOLATION: {LEDGER_REL} line {} was modified relative to base ref",
                    idx + 1
                ));
            }
        }
    }

    let mut seen_ids = BTreeSet::new();
    let mut prev_id: Option<String> = None;

    for (idx, line) in cur_lines.iter().enumerate() {
        let lineno = idx + 1;
        check_json_object_balance(line).map_err(|e| format!("{LEDGER_REL}:{lineno}: {e}"))?;

        let schemas = extract_all_string_values(line, "schema");
        if schemas.first().copied() != Some(EXPECTED_SCHEMA) {
            return Err(format!(
                "{LEDGER_REL}:{lineno}: schema must be `{EXPECTED_SCHEMA}`"
            ));
        }

        let run_ids = extract_all_string_values(line, "run_id");
        let Some(&run_id) = run_ids.first() else {
            return Err(format!("{LEDGER_REL}:{lineno}: missing `run_id`"));
        };
        if !is_valid_run_id(run_id) {
            return Err(format!(
                "{LEDGER_REL}:{lineno}: invalid run_id `{run_id}` (expected EXP-YYYY-MM-DD-NNN)"
            ));
        }
        if !seen_ids.insert(run_id.to_string()) {
            return Err(format!(
                "{LEDGER_REL}:{lineno}: duplicate run_id `{run_id}`"
            ));
        }
        if let Some(ref prev) = prev_id
            && run_id <= prev.as_str()
        {
            return Err(format!(
                "{LEDGER_REL}:{lineno}: run_id `{run_id}` must be strictly greater than `{prev}`"
            ));
        }
        prev_id = Some(run_id.to_string());

        let statuses = extract_all_string_values(line, "epistemic_status");
        let Some(&status) = statuses.first() else {
            return Err(format!("{LEDGER_REL}:{lineno}: missing `epistemic_status`"));
        };
        if !VALID_STATUSES.contains(&status) {
            return Err(format!(
                "{LEDGER_REL}:{lineno}: invalid epistemic_status `{status}`"
            ));
        }

        let shas = extract_all_string_values(line, "git_sha");
        let Some(&git_sha) = shas.first() else {
            return Err(format!("{LEDGER_REL}:{lineno}: missing `git_sha`"));
        };
        if !(7..=40).contains(&git_sha.len()) || !is_lower_hex(git_sha) {
            return Err(format!(
                "{LEDGER_REL}:{lineno}: invalid git_sha `{git_sha}`"
            ));
        }

        for key in [
            "sha256",
            "archive_sha256",
            "dataset_manifest_sha256",
            "ckpt_sha256",
        ] {
            for digest in extract_all_string_values(line, key) {
                if digest.len() != 64 || !is_lower_hex(digest) {
                    return Err(format!(
                        "{LEDGER_REL}:{lineno}: invalid 64-hex `{key}` value `{digest}`"
                    ));
                }
            }
        }

        for rtype in extract_all_string_values(line, "repo_type") {
            if rtype != "model" && rtype != "dataset" {
                return Err(format!(
                    "{LEDGER_REL}:{lineno}: invalid HF repo_type `{rtype}`"
                ));
            }
        }
        for rev in extract_all_string_values(line, "revision") {
            if rev.len() != 40 || !is_lower_hex(rev) {
                return Err(format!(
                    "{LEDGER_REL}:{lineno}: invalid 40-hex HF revision `{rev}`"
                ));
            }
        }
    }

    Ok(cur_lines.len())
}

const LEGACY_SHA_ERRATA: &[(&str, &str)] = &[("EXP-2026-12-22-004", "d1f94814")];

fn verify_git_shas_exist(root: &Path, current: &str) -> Result<(), String> {
    for (idx, line) in current
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .enumerate()
    {
        let lineno = idx + 1;
        let run_id = extract_all_string_values(line, "run_id")
            .first()
            .copied()
            .unwrap_or("");
        let Some(&git_sha) = extract_all_string_values(line, "git_sha").first() else {
            continue;
        };
        if LEGACY_SHA_ERRATA
            .iter()
            .any(|&(rid, sha)| rid == run_id && sha == git_sha)
        {
            continue;
        }
        let out = Command::new("git")
            .args(["cat-file", "-t", git_sha])
            .current_dir(root)
            .output()
            .map_err(|e| format!("git cat-file -t {git_sha}: {e}"))?;
        let kind = String::from_utf8_lossy(&out.stdout);
        if !out.status.success() || kind.trim() != "commit" {
            return Err(format!(
                "{LEDGER_REL}:{lineno}: git_sha `{git_sha}` for `{run_id}` is not a reachable commit object"
            ));
        }
    }
    Ok(())
}

fn load_base_ledger(root: &Path, base_ref: &str) -> Result<Option<String>, String> {
    if base_ref == "0000000000000000000000000000000000000000" {
        return Ok(None);
    }
    // Fail closed if BASE_REF itself is not a valid commit object.
    let check_ref = Command::new("git")
        .args(["rev-parse", "--verify", &format!("{base_ref}^{{commit}}")])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git rev-parse {base_ref}: {e}"))?;
    if !check_ref.status.success() {
        return Err(format!(
            "INVALID BASE_REF `{base_ref}`: {}",
            String::from_utf8_lossy(&check_ref.stderr).trim()
        ));
    }
    let spec = format!("{base_ref}:{LEDGER_REL}");
    let out = Command::new("git")
        .args(["show", &spec])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git show {spec}: {e}"))?;
    if out.status.success() {
        Ok(Some(String::from_utf8_lossy(&out.stdout).to_string()))
    } else {
        Ok(None)
    }
}

pub fn run(root: &Path, base_ref: Option<&str>) -> Result<(), String> {
    let path = root.join(LEDGER_REL);
    let current = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let base = match base_ref {
        Some(b) if !b.is_empty() => load_base_ledger(root, b)?,
        _ => None,
    };
    let count = validate_ledger_contents(&current, base.as_deref())?;
    verify_git_shas_exist(root, &current)?;
    println!("ledger-check: ok ({count} immutable records verified)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_A: &str = r#"{"schema":"smcts.experiment_ledger.v1","run_id":"EXP-2026-12-21-001","git_sha":"fede1d39","epistemic_status":"passed","outputs":[{"sha256":"dbf65a0e9b6ed29ca845c95875e8380acc6d8160d99c4ef5c7c6813af0ed7d36"}],"hf_pairing":[{"repo_type":"dataset","revision":"4cfc6010d86bdfac51f2300bacffa8463c3576c2"}]}"#;
    const SAMPLE_B: &str = r#"{"schema":"smcts.experiment_ledger.v1","run_id":"EXP-2026-12-22-002","git_sha":"41820104","epistemic_status":"inconclusive","outputs":[]}"#;

    #[test]
    fn accepts_valid_append_only_ledger() {
        let combined = format!("{SAMPLE_A}\n{SAMPLE_B}\n");
        let n = validate_ledger_contents(&combined, Some(SAMPLE_A)).expect("valid append");
        assert_eq!(n, 2);
    }

    #[test]
    fn rejects_modified_historical_line() {
        let tampered = SAMPLE_A.replace("passed", "failed");
        let combined = format!("{tampered}\n{SAMPLE_B}\n");
        let err = validate_ledger_contents(&combined, Some(SAMPLE_A))
            .expect_err("must reject historical edit");
        assert!(err.contains("APPEND-ONLY VIOLATION"));
    }

    #[test]
    fn rejects_non_monotonic_and_bad_digest() {
        let reversed = format!("{SAMPLE_B}\n{SAMPLE_A}\n");
        assert!(validate_ledger_contents(&reversed, None).is_err());

        let bad_sha = SAMPLE_A.replace(
            "dbf65a0e9b6ed29ca845c95875e8380acc6d8160d99c4ef5c7c6813af0ed7d36",
            "deadbeef",
        );
        assert!(validate_ledger_contents(&bad_sha, None).is_err());
    }
}
