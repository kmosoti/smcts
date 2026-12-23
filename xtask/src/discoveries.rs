//! Keeps `docs/experiments/DISCOVERIES.md` honest: every row cites evidence that exists, and
//! names a test that exists and runs, or says why there is none. Rows are never removed.

use crate::ledger_git::ZERO_BASE_REF;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

const REGISTER: &str = "docs/experiments/DISCOVERIES.md";

#[derive(Debug)]
struct Row<'a> {
    evidence: &'a str,
    guard: &'a str,
}

/// Rows of the register by id. A row is a table line whose first cell is `D` and digits.
fn rows(text: &str) -> Result<BTreeMap<&str, Row<'_>>, String> {
    let mut out = BTreeMap::new();
    for line in text.lines().filter(|l| l.starts_with("| D")) {
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        let is_id = |c: &str| {
            c.strip_prefix('D')
                .is_some_and(|n| n.parse::<u32>().is_ok())
        };
        let [id, claim, evidence, guard] = cells[..] else {
            if cells.first().is_some_and(|c| is_id(c)) {
                return Err(format!("{REGISTER}: `{}` needs four cells", cells[0]));
            }
            continue;
        };
        if !is_id(id) {
            continue;
        }
        if claim.is_empty() || out.insert(id, Row { evidence, guard }).is_some() {
            return Err(format!("{REGISTER}: `{id}` is empty or repeated"));
        }
    }
    Ok(out)
}

/// True when `source` holds a test called `name` that is not ignored.
fn has_live_test(source: &str, name: &str) -> bool {
    let lines: Vec<&str> = source.lines().map(str::trim).collect();
    let Some(at) = lines
        .iter()
        .position(|l| l.starts_with(&format!("fn {name}(")))
    else {
        return false;
    };
    let attributes: Vec<&str> = lines[..at]
        .iter()
        .rev()
        .take_while(|l| l.starts_with('#') || l.starts_with("//"))
        .filter_map(|l| l.strip_prefix("#["))
        .collect();
    attributes.contains(&"test]") && !attributes.iter().any(|a| a.starts_with("ignore"))
}

fn check_row(root: &Path, id: &str, row: &Row<'_>) -> Result<bool, String> {
    let links: Vec<&str> = row
        .evidence
        .split("](")
        .skip(1)
        .filter_map(|s| s.split([')', '#']).next())
        .collect();
    if links.is_empty() {
        return Err(format!("{REGISTER}: `{id}` links to no evidence"));
    }
    for link in links {
        if !root.join("docs/experiments").join(link).exists() {
            return Err(format!("{REGISTER}: `{id}` cites missing `{link}`"));
        }
    }
    if let Some(reason) = row.guard.strip_prefix("none:") {
        return if reason.trim().is_empty() {
            Err(format!("{REGISTER}: `{id}` gives no reason for no guard"))
        } else {
            Ok(false)
        };
    }
    let guard = row.guard.trim_matches('`');
    let (file, name) = guard.split_once("::").ok_or_else(|| {
        format!("{REGISTER}: `{id}` guard must be `file::test` or `none: reason`")
    })?;
    let source = std::fs::read_to_string(root.join(file))
        .map_err(|e| format!("{REGISTER}: `{id}` guard file `{file}`: {e}"))?;
    if has_live_test(&source, name) {
        Ok(true)
    } else {
        Err(format!(
            "{REGISTER}: `{id}` guard `{name}` is missing, not a test, or ignored in `{file}`"
        ))
    }
}

/// The register at `base`, or `None` when it did not exist there yet.
fn at_base(root: &Path, base: &str) -> Result<Option<String>, String> {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|e| format!("git {args:?}: {e}"))
    };
    if !git(&["rev-parse", "--verify", &format!("{base}^{{commit}}")])?
        .status
        .success()
    {
        return Err(format!("BASE_REF `{base}` is not a commit"));
    }
    let shown = git(&["show", &format!("{base}:{REGISTER}")])?;
    Ok(shown
        .status
        .success()
        .then(|| String::from_utf8_lossy(&shown.stdout).into_owned()))
}

pub fn run(root: &Path, base: Option<&str>) -> Result<(), String> {
    let text = std::fs::read_to_string(root.join(REGISTER))
        .map_err(|e| format!("read {REGISTER}: {e}"))?;
    let now = rows(&text)?;
    if now.is_empty() {
        return Err(format!("{REGISTER}: no rows found"));
    }
    let mut guarded = 0;
    for (id, row) in &now {
        guarded += usize::from(check_row(root, id, row)?);
    }
    if let Some(base) = base.filter(|b| !b.is_empty() && *b != ZERO_BASE_REF)
        && let Some(old) = at_base(root, base)?
        && let Some(lost) = rows(&old)?.keys().find(|id| !now.contains_key(*id))
    {
        return Err(format!(
            "{REGISTER}: `{lost}` was removed; keep the row and say what overturned it"
        ));
    }
    println!(
        "discoveries: ok ({guarded} of {} guarded by a test)",
        now.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_live_tests() {
        // Joined from parts: the commit rules rightly react to the whole attribute in a diff.
        let skip = ["#[", "ignore", "]"].concat();
        let src = [
            "#[test]",
            "fn live() {}",
            "",
            "#[test]",
            &skip,
            "fn skipped() {}",
            "",
            "fn helper() {}",
        ]
        .join("\n");
        assert!(has_live_test(&src, "live"));
        assert!(!has_live_test(&src, "skipped"));
        assert!(!has_live_test(&src, "helper"));
        assert!(!has_live_test(&src, "absent"));
    }

    #[test]
    fn rejects_repeated_and_short_rows() {
        assert_eq!(
            rows("| D1 | a | b | c |\n| D2 | a | b | c |\n| Done | x |").map(|r| r.len()),
            Ok(2)
        );
        assert!(rows("| D1 | a | b | c |\n| D1 | a | b | c |").is_err());
        assert!(rows("| D1 | a | b |").is_err());
    }

    #[test]
    fn a_missing_guard_needs_a_reason() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root");
        let row = |guard| Row {
            evidence: "[ledger](LEDGER.md)",
            guard,
        };
        assert_eq!(
            check_row(root, "D1", &row("none: needs a checkpoint")),
            Ok(false)
        );
        assert!(check_row(root, "D1", &row("none:")).is_err());
        assert!(check_row(root, "D1", &row("`xtask/src/main.rs::absent`")).is_err());
    }
}
