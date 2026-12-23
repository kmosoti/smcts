//! Task selection, usage statistics and the multi-threaded probe.

use super::search::{Arm, Counters, Ending, run};
use serde::{Deserialize, Serialize};
use smcts_verifier::metamath::goal::is_variant_label;
use smcts_verifier::metamath::kernel::check;
use smcts_verifier::metamath::{
    Action, Database, Library, StmtKind, Task, build_proof, cited_assertions,
};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const PROBE_SCHEMA: &str = "smcts.metamath_probe.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Split {
    Train,
    Dev,
    Sealed,
}

impl Split {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "train" => Some(Self::Train),
            "dev" => Some(Self::Dev),
            "sealed" => Some(Self::Sealed),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Train => "train",
            Self::Dev => "dev",
            Self::Sealed => "sealed",
        }
    }
}

#[must_use]
pub fn fnv1a(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[must_use]
pub fn split_of(label: &str) -> Split {
    match fnv1a(label) % 10 {
        0 => Split::Sealed,
        1 | 2 => Split::Dev,
        _ => Split::Train,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProbeRecord {
    pub schema: String,
    pub label: String,
    pub split: Split,
    pub arm: Arm,
    pub budget: u32,
    pub ending: Ending,
    #[serde(flatten)]
    pub counters: Counters,
    /// Assertions cited by the library's own proof, with repeats.
    pub library_steps: usize,
    /// Assertions cited by the proof found (0 when unsolved).
    pub found_steps: usize,
    pub kernel_accepted: bool,
    /// Kernel step labels of an accepted proof.
    pub proof: Vec<String>,
}

pub struct World {
    pub db: Database,
    pub lib: Library,
    /// Train proofs in database order: `(statement, lemmas cited)`.
    usage: Vec<(usize, Vec<usize>)>,
}

impl World {
    /// # Errors
    /// Fails when the database does not parse or lacks a propositional fragment.
    pub fn new(source: &str) -> Result<Self, String> {
        Self::with_lemma_cap(source, None)
    }

    /// `lemma_cap` is the difficulty dial: see `Library::limit_theorems`.
    ///
    /// # Errors
    /// As for [`World::new`].
    pub fn with_lemma_cap(source: &str, lemma_cap: Option<usize>) -> Result<Self, String> {
        let db = Database::parse(source).map_err(|e| format!("{}: {}", e.at, e.reason))?;
        let mut lib = Library::from_db(&db).ok_or("no propositional fragment")?;
        if let Some(cap) = lemma_cap {
            lib.limit_theorems(&db, cap);
        }
        let index: BTreeMap<usize, usize> = lib
            .lemmas
            .iter()
            .enumerate()
            .map(|(i, l)| (l.stmt, i))
            .collect();
        let theorem = |i: &usize| {
            let st = &db.statements[*i];
            st.kind == StmtKind::Theorem && split_of(&st.label) == Split::Train
        };
        let usage = (0..db.statements.len())
            .filter(theorem)
            .map(|i| {
                let cited = cited_assertions(&db, i);
                (
                    i,
                    cited.iter().filter_map(|c| index.get(c).copied()).collect(),
                )
            })
            .collect();
        Ok(Self { db, lib, usage })
    }

    /// Tasks of one split in database order.
    #[must_use]
    pub fn tasks(&self, split: Split) -> Vec<Task> {
        (0..self.db.statements.len())
            .filter(|&i| {
                let st = &self.db.statements[i];
                st.kind == StmtKind::Theorem
                    && split_of(&st.label) == split
                    && !is_variant_label(&st.label)
            })
            .filter_map(|i| self.lib.task(&self.db, i))
            .collect()
    }

    /// Add-one smoothed `-ln` usage frequency from train proofs that precede the task.
    #[must_use]
    pub fn lemma_costs(&self, task: &Task) -> Vec<f64> {
        let mut counts = vec![1.0f64; task.usable];
        for (_, cited) in self.usage.iter().take_while(|(stmt, _)| *stmt < task.stmt) {
            for &c in cited {
                counts[c] += 1.0;
            }
        }
        let total: f64 = counts.iter().sum();
        counts.iter().map(|c| -(c / total).ln()).collect()
    }

    #[must_use]
    pub fn attempt(
        &self,
        arm: Arm,
        split: Split,
        task: &Task,
        costs: &[f64],
        budget: u32,
    ) -> ProbeRecord {
        let label = self.db.statements[task.stmt].label.clone();
        let out = run(arm, &self.lib, task, costs, budget, fnv1a(&label));
        let proof = match out.ending {
            Ending::Solved => build_proof(&self.db, &self.lib, task, &out.path),
            _ => None,
        };
        // The search is untrusted: only the kernel decides whether this counts.
        let accepted = proof.filter(|p| check(&self.db, task.stmt, p).is_ok());
        let lemma = |a: &&Action| matches!(a, Action::Lemma(_));
        ProbeRecord {
            schema: PROBE_SCHEMA.to_string(),
            label,
            split,
            arm,
            budget,
            ending: out.ending,
            counters: out.counters,
            library_steps: cited_assertions(&self.db, task.stmt).len(),
            found_steps: out.path.iter().filter(lemma).count(),
            kernel_accepted: accepted.is_some(),
            proof: super::export::step_labels(&self.db, accepted.as_deref().unwrap_or_default()),
        }
    }

    /// Run every arm on every task. Output order does not depend on `threads`.
    #[must_use]
    pub fn probe(
        &self,
        split: Split,
        tasks: &[Task],
        arms: &[Arm],
        budget: u32,
        threads: usize,
    ) -> Vec<ProbeRecord> {
        let next = AtomicUsize::new(0);
        let done: Mutex<BTreeMap<usize, Vec<ProbeRecord>>> = Mutex::new(BTreeMap::new());
        std::thread::scope(|s| {
            for _ in 0..threads.max(1) {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(task) = tasks.get(i) else { break };
                        let costs = self.lemma_costs(task);
                        let recs = arms
                            .iter()
                            .map(|&a| self.attempt(a, split, task, &costs, budget))
                            .collect();
                        if let Ok(mut d) = done.lock() {
                            d.insert(i, recs);
                        }
                    }
                });
            }
        });
        let done = done
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        done.into_values().flatten().collect()
    }
}
