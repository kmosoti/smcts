use crate::ledger::{LEDGER_REL, extract_all_string_values};
use std::path::Path;
use std::process::Command;

pub(crate) const ZERO_BASE_REF: &str = "0000000000000000000000000000000000000000";

/// Maps immutable historical `git_sha` values recorded prior to rebase-merge
/// onto their canonical `develop` ancestor commits: `(run_id, recorded_sha, develop_sha)`.
pub(crate) const LEGACY_SHA_ERRATA: &[(&str, &str, &str)] = &[
    ("EXP-2026-12-22-004", "d1f94814", "ed8fda7f3b2e"),
    ("EXP-2026-12-22-006", "7377c439134e", "76a716b51156"),
    ("EXP-2026-12-22-007", "7377c439134e", "76a716b51156"),
    ("EXP-2026-12-22-008", "7377c439134e", "76a716b51156"),
    ("EXP-2026-12-22-009", "7377c439134e", "76a716b51156"),
    ("EXP-2026-12-22-010", "7377c439134e", "76a716b51156"),
];

pub(crate) fn resolve_errata_sha<'a>(run_id: &str, git_sha: &'a str) -> (&'a str, bool) {
    for &(rid, recorded, canonical) in LEGACY_SHA_ERRATA {
        if rid == run_id && recorded == git_sha {
            return (canonical, true);
        }
    }
    (git_sha, false)
}

fn is_ancestor(root: &Path, sha: &str, target: &str) -> Result<bool, String> {
    let out = Command::new("git")
        .args(["merge-base", "--is-ancestor", sha, target])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git merge-base {sha} {target}: {e}"))?;
    Ok(out.status.success())
}

pub(crate) fn verify_git_shas_exist(
    root: &Path,
    current: &str,
    base_ref: Option<&str>,
    base_line_count: Option<usize>,
) -> Result<(), String> {
    let active_base = base_ref.filter(|b| !b.is_empty() && *b != ZERO_BASE_REF);
    let prev_count = base_line_count.unwrap_or(0);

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
        let (effective_sha, is_errata) = resolve_errata_sha(run_id, git_sha);
        if !is_ancestor(root, effective_sha, "HEAD")? {
            if is_errata {
                return Err(format!(
                    "{LEDGER_REL}:{lineno}: canonical errata git_sha `{effective_sha}` (for recorded `{git_sha}`, `{run_id}`) is not reachable from HEAD"
                ));
            }
            return Err(format!(
                "{LEDGER_REL}:{lineno}: git_sha `{git_sha}` for `{run_id}` is not reachable from HEAD"
            ));
        }

        if let Some(b) = active_base
            && idx >= prev_count
            && !is_errata
            && !is_ancestor(root, git_sha, b)?
        {
            return Err(format!(
                "{LEDGER_REL}:{lineno}: newly appended git_sha `{git_sha}` for `{run_id}` is not an ancestor of BASE_REF `{b}` (cite an already-merged develop SHA so rebase-merge cannot rewrite it)"
            ));
        }
    }
    Ok(())
}

pub(crate) fn load_base_ledger(root: &Path, base_ref: &str) -> Result<Option<String>, String> {
    if base_ref == ZERO_BASE_REF {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask sits at workspace root")
            .to_path_buf()
    }

    #[test]
    fn errata_maps_pr38_and_exp004_to_develop_commits() {
        assert_eq!(
            resolve_errata_sha("EXP-2026-12-22-004", "d1f94814"),
            ("ed8fda7f3b2e", true)
        );
        for rid in [
            "EXP-2026-12-22-006",
            "EXP-2026-12-22-007",
            "EXP-2026-12-22-008",
            "EXP-2026-12-22-009",
            "EXP-2026-12-22-010",
        ] {
            assert_eq!(
                resolve_errata_sha(rid, "7377c439134e"),
                ("76a716b51156", true)
            );
        }
        assert_eq!(
            resolve_errata_sha("EXP-2026-12-23-011", "7377c439134e"),
            ("7377c439134e", false)
        );
    }

    #[test]
    fn workspace_ledger_passes_against_head_and_develop_base() {
        let root = workspace_root();
        let current = fs::read_to_string(root.join(LEDGER_REL)).expect("read ledger");
        verify_git_shas_exist(&root, &current, None, None).expect("HEAD check");
        let pinned = load_base_ledger(&root, "be4dcf32a7b1")
            .expect("load pinned base ledger")
            .expect("pinned base ledger exists");
        let pinned_lines = pinned.lines().filter(|l| !l.trim().is_empty()).count();
        verify_git_shas_exist(&root, &pinned, Some("be4dcf32a7b1"), Some(pinned_lines))
            .expect("BASE_REF check");
    }

    #[test]
    fn rejects_newly_appended_sha_not_in_base_ref() {
        let root = workspace_root();
        let line = r#"{"schema":"smcts.experiment_ledger.v1","run_id":"EXP-2026-12-23-011","git_sha":"be4dcf32a7b1","epistemic_status":"passed","outputs":[]}"#;
        let err = verify_git_shas_exist(&root, line, Some("ab683b880a66"), Some(0))
            .expect_err("must reject unmerged PR-local SHA");
        assert!(
            err.contains("not an ancestor of BASE_REF"),
            "unexpected error: {err}"
        );
    }
}
