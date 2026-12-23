//! Fixture extraction from `set.mm`, and export of found proofs for an outside checker.

use super::probe::ProbeRecord;
use smcts_verifier::metamath::{Database, Step, StmtKind};
use std::fmt::Write;

#[must_use]
pub fn step_labels(db: &Database, steps: &[Step]) -> Vec<String> {
    steps
        .iter()
        .filter_map(|s| match s {
            Step::Cite(i) => Some(db.statements[*i].label.clone()),
            _ => None,
        })
        .collect()
}

/// Copy `source` up to the section that contains `$p`/`$a` label `before`, without comments.
///
/// # Errors
/// Fails when the label is absent.
pub fn extract(source: &str, before: &str, provenance: &str) -> Result<String, String> {
    let mut out = format!(
        "$( Classical propositional calculus from set.mm, comments removed.\n   \
         Public domain (CC0 1.0). Source: https://github.com/metamath/set.mm\n   \
         Commit: {provenance}. Everything before `{before}`.\n   \
         Regenerate with `smcts metamath extract`. Do not edit. $)\n"
    );
    // `scope_start` is where the outermost open scope began in `out`.
    let (mut line, mut depth, mut scope_start, mut in_comment) = (String::new(), 0usize, 0, false);
    let mut prev = "";
    for tok in source.split_ascii_whitespace() {
        match tok {
            "$(" => in_comment = true,
            "$)" => in_comment = false,
            _ if in_comment => {}
            _ => {
                if matches!(tok, "$a" | "$p") && prev == before {
                    if depth > 0 {
                        out.truncate(scope_start);
                    }
                    return Ok(out);
                }
                if tok == "${" {
                    if depth == 0 {
                        scope_start = out.len();
                    }
                    depth += 1;
                }
                line.push_str(tok);
                if matches!(tok, "$." | "${" | "$}") {
                    out.push_str(&line);
                    out.push('\n');
                    line.clear();
                    if tok == "$}" {
                        depth = depth.saturating_sub(1);
                    }
                } else {
                    line.push(' ');
                }
                prev = tok;
            }
        }
    }
    Err(format!("label `{before}` not found"))
}

/// Append every accepted proof to `base` as a new theorem `<label>.<arm>`.
///
/// # Errors
/// Fails when a record names an unknown theorem.
pub fn export(db: &Database, base: &str, records: &[ProbeRecord]) -> Result<String, String> {
    let mut out = base.to_string();
    for r in records.iter().filter(|r| r.kernel_accepted) {
        let idx = db.find(&r.label).ok_or("unknown label in records")?;
        let st = &db.statements[idx];
        let name = format!("{}.{}", r.label, r.arm.as_str());
        let mut renamed: Vec<(&str, String)> = Vec::new();
        out.push_str("${\n");
        for &h in &st.hyps {
            let hyp = &db.statements[h];
            if hyp.kind == StmtKind::Essential {
                let new = format!("{name}.{}", renamed.len() + 1);
                let _ = writeln!(out, "  {new} $e {} $.", db.render(&hyp.expr));
                renamed.push((&hyp.label, new));
            }
        }
        let steps: Vec<&str> = r
            .proof
            .iter()
            .map(|l| {
                renamed
                    .iter()
                    .find(|(old, _)| old == l)
                    .map_or(l.as_str(), |(_, n)| n)
            })
            .collect();
        let _ = writeln!(
            out,
            "  {name} $p {} $= {} $.\n$}}",
            db.render(&st.expr),
            steps.join(" ")
        );
    }
    Ok(out)
}
