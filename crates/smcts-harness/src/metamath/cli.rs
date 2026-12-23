//! `smcts metamath <verify|probe|export|extract>`.

use super::export::{export, extract};
use super::probe::{ProbeRecord, Split, World};
use super::search::Arm;
use super::summary::summarize;
use smcts_verifier::metamath::kernel::verify;
use smcts_verifier::metamath::semantics::judge;
use smcts_verifier::metamath::{Database, StmtKind, Verdict};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;

pub const DEFAULT_MM: &str = "verification/metamath/propositional.mm";
const USAGE: &str = "usage: smcts metamath <verify|probe|export|extract> [--key value ...]";

struct Flags(BTreeMap<String, String>);

impl Flags {
    fn parse(args: &[String], known: &[&str]) -> Result<Self, String> {
        let mut out = BTreeMap::new();
        for pair in args.chunks(2) {
            match pair {
                [k, v] if known.contains(&k.as_str()) => out.insert(k.clone(), v.clone()),
                [k, ..] => return Err(format!("unknown flag or missing value: {k}")),
                [] => None,
            };
        }
        Ok(Self(out))
    }

    fn get<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.0.get(key).map_or(default, String::as_str)
    }

    fn need(&self, key: &str) -> Result<&str, String> {
        self.0
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| format!("missing {key}"))
    }

    fn number<T: std::str::FromStr>(&self, key: &str, default: &str) -> Result<T, String> {
        self.get(key, default)
            .parse()
            .map_err(|_| format!("invalid {key}"))
    }
}

fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// # Errors
/// Returns a message for bad arguments, I/O failures, or any rejected proof.
pub fn cmd_metamath(args: &[String]) -> Result<(), String> {
    let (sub, rest) = args.split_first().ok_or(USAGE)?;
    match sub.as_str() {
        "verify" => cmd_verify(rest),
        "probe" => cmd_probe(rest),
        "export" => cmd_export(rest),
        "extract" => cmd_extract(rest),
        _ => Err(USAGE.to_string()),
    }
}

/// Check every proof, and every assertion the truth tables can decide.
fn cmd_verify(args: &[String]) -> Result<(), String> {
    let flags = Flags::parse(args, &["--mm"])?;
    let source = read(flags.get("--mm", DEFAULT_MM))?;
    let db = Database::parse(&source).map_err(|e| format!("{}: {}", e.at, e.reason))?;
    let (mut theorems, mut failures) = (0usize, 0usize);
    for (i, st) in db.statements.iter().enumerate() {
        if st.kind != StmtKind::Theorem {
            continue;
        }
        theorems += 1;
        if let Err(v) = verify(&db, i) {
            failures += 1;
            eprintln!("{}: {v:?}", st.label);
        }
    }
    let world = World::new(&source)?;
    let (mut decided, mut refuted) = (0usize, 0usize);
    for lemma in &world.lib.lemmas {
        match judge(
            &world.lib.grammar,
            &lemma_hyps(&world, lemma.stmt),
            &goal(&world, lemma.stmt),
        ) {
            Verdict::Live => decided += 1,
            Verdict::Refuted(_) => {
                refuted += 1;
                eprintln!(
                    "{}: false under truth tables",
                    db.statements[lemma.stmt].label
                );
            }
            Verdict::Unknown => {}
        }
    }
    println!(
        "{{\"theorems\":{theorems},\"rejected\":{failures},\"propositional\":{},\"semantically_true\":{decided},\"semantically_false\":{refuted}}}",
        world.lib.lemmas.len()
    );
    if failures + refuted == 0 {
        Ok(())
    } else {
        Err("verification failed".to_string())
    }
}

fn lemma_hyps(w: &World, stmt: usize) -> Vec<smcts_verifier::metamath::Term> {
    w.lib.task(&w.db, stmt).map(|t| t.hyps).unwrap_or_default()
}

fn goal(w: &World, stmt: usize) -> Vec<smcts_verifier::metamath::Term> {
    w.lib
        .task(&w.db, stmt)
        .map(|t| t.goal)
        .into_iter()
        .collect()
}

fn cmd_probe(args: &[String]) -> Result<(), String> {
    let known = [
        "--mm",
        "--split",
        "--arms",
        "--budget",
        "--limit",
        "--threads",
        "--out",
        "--unseal",
        "--lemma-cap",
        "--stride",
    ];
    let flags = Flags::parse(args, &known)?;
    let split = Split::parse(flags.get("--split", "dev")).ok_or("invalid --split")?;
    if split == Split::Sealed && flags.get("--unseal", "no") != "yes" {
        return Err("the sealed split needs `--unseal yes` and a recorded lock".to_string());
    }
    let arms: Vec<Arm> = match flags.get("--arms", "all") {
        "all" => Arm::ALL.to_vec(),
        csv => csv
            .split(',')
            .map(|a| Arm::parse(a).ok_or_else(|| format!("unknown arm: {a}")))
            .collect::<Result<_, _>>()?,
    };
    let budget: u32 = flags.number("--budget", "1024")?;
    let limit: usize = flags.number("--limit", "1000000")?;
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let threads: usize = flags.number("--threads", &cores.to_string())?;

    let cap = match flags.get("--lemma-cap", "none") {
        "none" => None,
        n => Some(n.parse().map_err(|_| "invalid --lemma-cap")?),
    };
    let stride: usize = flags.number("--stride", "1")?;

    let world = World::with_lemma_cap(&read(flags.get("--mm", DEFAULT_MM))?, cap)?;
    let mut tasks: Vec<_> = world
        .tasks(split)
        .into_iter()
        .step_by(stride.max(1))
        .collect();
    tasks.truncate(limit);
    let records = world.probe(split, &tasks, &arms, budget, threads);
    let summary = summarize(&records, budget);
    let text = serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?;
    if let Some(dir) = flags.0.get("--out") {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let mut lines = String::new();
        for r in &records {
            let line = serde_json::to_string(r).map_err(|e| e.to_string())?;
            let _ = writeln!(lines, "{line}");
        }
        write(&Path::new(dir).join("probe.jsonl"), &lines)?;
        write(&Path::new(dir).join("summary.json"), &text)?;
    }
    println!("{text}");
    if summary.rejected_by_kernel == 0 {
        Ok(())
    } else {
        Err("the kernel rejected a proof the search claimed".to_string())
    }
}

fn cmd_export(args: &[String]) -> Result<(), String> {
    let flags = Flags::parse(args, &["--mm", "--in", "--out"])?;
    let source = read(flags.get("--mm", DEFAULT_MM))?;
    let db = Database::parse(&source).map_err(|e| format!("{}: {}", e.at, e.reason))?;
    let records: Vec<ProbeRecord> = read(flags.need("--in")?)?
        .lines()
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    write(
        Path::new(flags.need("--out")?),
        &export(&db, &source, &records)?,
    )
}

fn cmd_extract(args: &[String]) -> Result<(), String> {
    let flags = Flags::parse(args, &["--mm", "--before", "--commit", "--out"])?;
    let source = read(flags.need("--mm")?)?;
    let text = extract(&source, flags.need("--before")?, flags.need("--commit")?)?;
    write(Path::new(flags.need("--out")?), &text)
}
