//! The incubation loop on the Metamath world. An architect proposes statements, truth tables
//! refute the false ones, the prover attempts the rest, and only kernel-checked lemmas survive
//! into the next generation. Uses train theorems only.

use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_harness::metamath::export::step_labels;
use smcts_harness::metamath::probe::{Split, World};
use smcts_harness::metamath::search::{Arm, Ending, run};
use smcts_harness::metamath::summary::mcnemar_exact;
use smcts_verifier::metamath::kernel::{check, verify};
use smcts_verifier::metamath::semantics::judge;
use smcts_verifier::metamath::{Database, Library, StmtKind, Term, Verdict, build_proof};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const FIXTURE: &str = include_str!("../../../verification/metamath/propositional.mm");
const STUDY_BUDGET: u32 = 256;
const EXAM_BUDGET: u32 = 1024;
const ROUNDS: usize = 8;
const PER_ROUND: usize = 100;
const THREADS: usize = 4;

/// Hypotheses and conclusion as Metamath text without the `|-`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Statement {
    hyps: Vec<String>,
    goal: String,
}

impl Statement {
    /// Variables renamed by first use, so renamings of one statement compare equal.
    fn canonical(&self) -> Self {
        let mut names: BTreeMap<String, String> = BTreeMap::new();
        let vars = ["ph", "ps", "ch", "th", "ta", "et", "ze", "si", "rh", "mu", "la", "ka"];
        let mut rename = |s: &String| {
            let word = |w: &str| {
                if !vars.contains(&w) {
                    return w.to_string();
                }
                let n = names.len();
                names.entry(w.to_string()).or_insert_with(|| format!("v{n}")).clone()
            };
            s.split(' ').map(word).collect::<Vec<_>>().join(" ")
        };
        let goal = rename(&self.goal);
        let mut hyps: Vec<String> = self.hyps.iter().map(&mut rename).collect();
        hyps.sort();
        Self { hyps, goal }
    }

    fn block(&self, name: &str, proof: &str) -> String {
        let mut out = "${\n".to_string();
        for (i, h) in self.hyps.iter().enumerate() {
            let _ = writeln!(out, "  {name}.{} $e |- {h} $.", i + 1);
        }
        let _ = writeln!(out, "  {name} $p |- {} $= {proof} $.\n$}}", self.goal);
        out
    }
}

/// Everything that survives a generation: verified theorems as ordinary Metamath text.
#[derive(Clone, Default)]
struct Soul {
    text: String,
    lemmas: Vec<String>,
    /// Kept in the text because later proofs cite them, but not offered to the search.
    hidden: BTreeSet<String>,
}

impl Soul {
    /// Offer only lemmas that at least `k` other surviving proofs cite.
    fn keep_reused(&mut self, k: usize) {
        for name in &self.lemmas {
            let cites = |proof: &str| proof.split_whitespace().any(|w| w == name);
            let uses = self.text.split("$}").filter(|b| b.split_once("$=").is_some_and(|(_, p)| cites(p)));
            if uses.count() < k {
                self.hidden.insert(name.clone());
            }
        }
    }
}

struct Attempt {
    solved: bool,
    calls: u32,
    proof: String,
}

/// Attempt every statement with the current library. `keep` selects usable fixture theorems.
fn attempt(soul: &Soul, tasks: &[(String, Statement)], keep: &BTreeSet<usize>, budget: u32) -> Vec<Attempt> {
    let mut source = format!("{FIXTURE}{}", soul.text);
    let inherited = Database::parse(&source).expect("soul parses").statements.len();
    for (name, s) in tasks {
        source.push_str(&s.block(name, "?"));
    }
    let db = Database::parse(&source).expect("tasks parse");
    let fixture_end = db.find("cadtru").expect("last fixture theorem");
    let mut lib = Library::from_db(&db).expect("propositional fragment");
    lib.lemmas.retain(|l| {
        let axiom = db.statements[l.stmt].kind == StmtKind::Axiom;
        axiom
            || keep.contains(&l.stmt)
            || (l.stmt > fixture_end && l.stmt < inherited && !soul.hidden.contains(&db.statements[l.stmt].label))
    });
    let costs = vec![1.0; lib.lemmas.len()];
    let one = |(name, _): &(String, Statement)| {
        let stmt = db.find(name).expect("task exists");
        let task = lib.task(&db, stmt).expect("propositional task");
        let out = run(Arm::SizeRefute, &lib, &task, &costs, budget, 0);
        let proof = (out.ending == Ending::Solved)
            .then(|| build_proof(&db, &lib, &task, &out.path))
            .flatten()
            .filter(|p| check(&db, stmt, p).is_ok());
        Attempt {
            solved: proof.is_some(),
            calls: out.counters.calls,
            proof: step_labels(&db, &proof.unwrap_or_default()).join(" "),
        }
    };
    std::thread::scope(|s| {
        let one = &one;
        let jobs: Vec<_> = tasks
            .chunks(tasks.len().div_ceil(THREADS).max(1))
            .map(|c| s.spawn(move || c.iter().map(one).collect::<Vec<_>>()))
            .collect();
        jobs.into_iter().flat_map(|j| j.join().expect("worker finishes")).collect()
    })
}

fn formula(rng: &mut ChaCha8Rng, depth: usize) -> String {
    if depth == 0 || rng.random_bool(0.3) {
        return ["ph", "ps", "ch"][rng.random_range(0..3)].to_string();
    }
    if rng.random_bool(0.2) {
        return format!("-. {}", formula(rng, depth - 1));
    }
    // Implication is drawn more often: it is the only connective modus ponens can use.
    let op = ["->", "->", "/\\", "\\/", "<->"][rng.random_range(0..5)];
    format!("( {} {op} {} )", formula(rng, depth - 1), formula(rng, depth - 1))
}

struct Architect {
    world: World,
    seen: BTreeSet<Statement>,
    proposed: usize,
    refuted: usize,
}

impl Architect {
    fn term(&self, s: &str) -> Term {
        let words = std::iter::once("|-").chain(s.split(' '));
        let expr: Vec<_> = words.map(|t| self.world.db.symbol(t).expect("known symbol")).collect();
        self.world.lib.grammar.parse_assertion(&expr).expect("well formed")
    }

    /// A new statement that truth tables accept and in which every hypothesis is needed.
    fn propose(&mut self, rng: &mut ChaCha8Rng) -> Statement {
        loop {
            let n = rng.random_range(0..3);
            let hyps: Vec<String> = (0..n).map(|_| formula(rng, 2)).collect();
            let s = Statement { hyps, goal: formula(rng, 3) };
            self.proposed += 1;
            let hyps: Vec<Term> = s.hyps.iter().map(|h| self.term(h)).collect();
            let goal = [self.term(&s.goal)];
            let holds = |hyps: &[Term]| judge(&self.world.lib.grammar, hyps, &goal) == Verdict::Live;
            if !holds(&hyps) {
                self.refuted += 1;
                continue;
            }
            let needed = (0..hyps.len()).all(|i| {
                let mut fewer = hyps.clone();
                fewer.remove(i);
                !holds(&fewer)
            });
            if needed && self.seen.insert(s.canonical()) {
                return s;
            }
        }
    }
}

/// `(name, study own proofs of human statements, architect, minimum cost to keep, minimum reuse)`.
const ARMS: [(&str, bool, bool, u32, usize); 6] = [
    ("birthright", false, false, 0, 0),
    ("study_human", true, false, 0, 0),
    ("incubate_any", false, true, 0, 0),
    ("incubate_band", false, true, 8, 0),
    ("incubate_reused", false, true, 0, 2),
    ("human_library", false, false, 0, 0),
];

pub fn report() {
    for birthright in [25, 100] {
        for seed in [11, 12, 13] {
            generation(birthright, seed);
        }
    }
}

fn generation(start: usize, seed: u64) {
    let world = World::new(FIXTURE).expect("fixture loads");
    let text = |stmt: usize| -> Statement {
        let st = &world.db.statements[stmt];
        let body = |e: &[u32]| world.db.render(&e[1..]);
        let essential = |h: &&usize| world.db.statements[**h].kind == StmtKind::Essential;
        let hyps = st.hyps.iter().filter(essential).map(|&h| body(&world.db.statements[h].expr)).collect();
        Statement { hyps, goal: body(&st.expr) }
    };
    let theorem = |s: &usize| world.db.statements[*s].kind == StmtKind::Theorem;
    let theorems = world.lib.lemmas.iter().map(|l| l.stmt).filter(theorem);
    let birthright: BTreeSet<usize> = theorems.take(start).collect();
    let mut train: Vec<usize> = world.tasks(Split::Train).iter().map(|t| t.stmt).collect();
    train.retain(|s| !birthright.contains(s));
    let (exam, study): (Vec<_>, Vec<_>) = train.iter().enumerate().partition(|(i, _)| i % 5 == 0);
    let named = |v: Vec<(usize, &usize)>, tag: &str| -> Vec<(String, Statement)> {
        v.iter().map(|&(i, &s)| (format!("{tag}{i}"), text(s))).collect()
    };
    let human: BTreeSet<usize> = study.iter().map(|&(_, &s)| s).chain(birthright.iter().copied()).collect();
    let (exam, study) = (named(exam, "x"), named(study, "s"));
    // Neither the architect nor the study list may contain a renamed exam statement.
    let held_out: BTreeSet<Statement> = exam.iter().map(|(_, s)| s.canonical()).collect();
    let study: Vec<_> = study.into_iter().filter(|(_, s)| !held_out.contains(&s.canonical())).collect();

    let mut results: BTreeMap<&str, Vec<bool>> = BTreeMap::new();
    for (arm, studies, invents, min_calls, min_reuse) in ARMS {
        // Arms that do not depend on the seed run once.
        if !invents && seed != 11 && arm != "birthright" {
            continue;
        }
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut architect = Architect {
            world: World::new(FIXTURE).expect("fixture loads"),
            seen: held_out.clone(),
            proposed: 0,
            refuted: 0,
        };
        let (mut soul, mut spent, mut tried, mut solved) = (Soul::default(), 0u32, 0, 0);
        for round in 0..if studies || invents { ROUNDS } else { 0 } {
            let tasks: Vec<(String, Statement)> = if studies {
                study.chunks(study.len().div_ceil(ROUNDS)).nth(round).unwrap_or_default().to_vec()
            } else {
                (0..PER_ROUND).map(|i| (format!("c{round}x{i}"), architect.propose(&mut rng))).collect()
            };
            for ((name, s), a) in tasks.iter().zip(attempt(&soul, &tasks, &birthright, STUDY_BUDGET)) {
                tried += 1;
                spent += a.calls;
                solved += usize::from(a.solved);
                // The band drops statements the current library already proves almost for free.
                if a.solved && a.calls >= min_calls {
                    soul.text.push_str(&s.block(name, &a.proof));
                    soul.lemmas.push(name.clone());
                }
            }
        }
        soul.keep_reused(min_reuse);
        // Re-check everything that survived from the text alone.
        let db = Database::parse(&format!("{FIXTURE}{}", soul.text)).expect("soul parses");
        let mut theorems = (0..db.statements.len()).filter(|&i| db.statements[i].kind == StmtKind::Theorem);
        let sound = theorems.all(|i| verify(&db, i).is_ok());
        let keep = if arm == "human_library" { &human } else { &birthright };
        let marks: Vec<bool> = attempt(&soul, &exam, keep, EXAM_BUDGET).iter().map(|a| a.solved).collect();
        let versus = results.get("birthright").map_or((0, 0), |base| {
            let count = |f: &dyn Fn(bool, bool) -> bool| marks.iter().zip(base).filter(|(x, y)| f(**x, **y)).count();
            (count(&|x, y| x && !y), count(&|x, y| !x && y))
        });
        println!(
            "{{\"exp\":\"soul\",\"birthright\":{start},\"seed\":{seed},\"arm\":\"{arm}\",\"exam\":{},\"exam_solved\":{},\"wins\":{},\"losses\":{},\"p\":{:.4},\"lemmas_offered\":{},\"attempted\":{tried},\"proved\":{solved},\"calls_spent\":{spent},\"proposed\":{},\"refuted\":{},\"all_proofs_recheck\":{sound}}}",
            marks.len(),
            marks.iter().filter(|m| **m).count(),
            versus.0,
            versus.1,
            mcnemar_exact(versus.0, versus.1),
            soul.lemmas.len() - soul.hidden.len(),
            architect.proposed,
            architect.refuted,
        );
        results.insert(arm, marks);
    }
}
