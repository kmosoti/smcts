use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

pub use crate::cache::NegativeCache;
use crate::provenance::Reason;
use crate::types::{ClauseId, DecisionLevel, Lit, VarId};

mod neg_core {
    use alloc::collections::BTreeSet;
    use alloc::vec::Vec;

    use crate::machine::CoreWriteCap;
    use crate::types::{Clause, ClauseId, CoreError, Exactness, Lit};

    /// Strictly append-only proved conflict core (`R-_core`).
    /// Mutation requires `&CoreWriteCap`, which can only be constructed inside `machine.rs`.
    #[derive(Debug, Clone, Default)]
    pub struct NegativeCore {
        clauses: BTreeSet<Vec<Lit>>,
        clause_records: Vec<Clause>,
    }

    impl NegativeCore {
        #[must_use]
        pub fn new() -> Self {
            Self::default()
        }

        pub(crate) fn push_proved(
            &mut self,
            _cap: &CoreWriteCap,
            clause: Clause,
        ) -> Result<ClauseId, CoreError> {
            if clause.lits.is_empty() {
                return Err(CoreError::EmptyClause);
            }
            if clause.exactness != Exactness::Proved {
                return Err(CoreError::NotProvedForCore);
            }
            if clause.lbd > 2 {
                return Err(CoreError::LbdExceedsCoreLimit {
                    lbd: clause.lbd,
                    max: 2,
                });
            }
            let key = clause.canonical_lits();
            if key.is_empty() {
                return Err(CoreError::EmptyClause);
            }
            if self.clauses.contains(&key) {
                for (idx, rec) in self.clause_records.iter().enumerate() {
                    if rec.canonical_lits() == key {
                        return Ok(ClauseId::core(idx as u32));
                    }
                }
            }
            let idx = self.clause_records.len() as u32;
            self.clauses.insert(key);
            self.clause_records.push(clause);
            Ok(ClauseId::core(idx))
        }

        #[must_use]
        pub fn len(&self) -> usize {
            self.clause_records.len()
        }

        #[must_use]
        pub fn is_empty(&self) -> bool {
            self.clause_records.is_empty()
        }

        #[must_use]
        pub fn clauses(&self) -> &[Clause] {
            &self.clause_records
        }

        #[must_use]
        pub fn get(&self, id: ClauseId) -> Option<&Clause> {
            if id.tier_tag() != ClauseId::CORE_TAG {
                return None;
            }
            self.clause_records.get(id.raw_index())
        }

        #[must_use]
        pub fn contains_canonical(&self, lits: &[Lit]) -> bool {
            let mut key = lits.to_vec();
            key.sort_unstable();
            key.dedup();
            self.clauses.contains(&key)
        }
    }
}

pub use neg_core::NegativeCore;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhaseKey {
    pub start_hash: u64,
    pub end_hash: u64,
    pub context_hash: u64,
}

impl PhaseKey {
    #[must_use]
    pub const fn new(start_hash: u64, end_hash: u64, context_hash: u64) -> Self {
        Self {
            start_hash,
            end_hash,
            context_hash,
        }
    }

    #[must_use]
    pub fn from_bytes(start: &[u8], end: &[u8], context: &[u8]) -> Self {
        Self {
            start_hash: fnv1a_64(start),
            end_hash: fnv1a_64(end),
            context_hash: fnv1a_64(context),
        }
    }
}

#[must_use]
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

#[derive(Debug, Clone, Default)]
pub struct PhaseSaving {
    saved: BTreeMap<(PhaseKey, VarId), bool>,
}

impl PhaseSaving {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn save(&mut self, key: PhaseKey, var: VarId, polarity: bool) {
        self.saved.insert((key, var), polarity);
    }

    #[must_use]
    pub fn get(&self, key: PhaseKey, var: VarId) -> Option<bool> {
        self.saved.get(&(key, var)).copied()
    }

    pub fn hints_for_key(&self, key: PhaseKey) -> Vec<(VarId, bool)> {
        self.saved
            .iter()
            .filter_map(|(&(k, var), &pol)| if k == key { Some((var, pol)) } else { None })
            .collect()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.saved.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.saved.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrailEntry {
    pub lit: Lit,
    pub level: DecisionLevel,
    pub implied_level: DecisionLevel,
    pub reason: Reason,
}

#[derive(Debug, Clone, Default)]
pub struct PositiveTrail {
    entries: Vec<TrailEntry>,
    current_level: DecisionLevel,
}

impl PositiveTrail {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn entries(&self) -> &[TrailEntry] {
        &self.entries
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn current_level(&self) -> DecisionLevel {
        self.current_level
    }

    pub fn set_current_level(&mut self, level: DecisionLevel) {
        self.current_level = level;
    }

    pub fn push(&mut self, entry: TrailEntry) {
        self.entries.push(entry);
    }

    #[must_use]
    pub fn locked_reasons(&self) -> BTreeSet<ClauseId> {
        let mut out = BTreeSet::new();
        for entry in &self.entries {
            if let Reason::Propagated(cid) = entry.reason {
                out.insert(cid);
            }
        }
        out
    }

    pub fn compact_to_level<F>(&mut self, target: DecisionLevel, mut on_retract: F)
    where
        F: FnMut(TrailEntry),
    {
        let old = core::mem::take(&mut self.entries);
        self.entries.reserve(old.len());
        for entry in old {
            if entry.level <= target {
                self.entries.push(entry);
            } else {
                on_retract(entry);
            }
        }
        self.current_level = target;
    }
}
