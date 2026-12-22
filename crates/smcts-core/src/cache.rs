use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use crate::types::{Clause, ClauseId, CoreError, Exactness};

#[derive(Debug, Clone)]
pub struct NegativeCache {
    entries: BTreeMap<ClauseId, Clause>,
    max_capacity: usize,
    forget_interval: u64,
    next_forget_at: u64,
    next_seq: u32,
    evictions: u64,
}

impl NegativeCache {
    #[must_use]
    pub fn new(max_capacity: usize, initial_forget_interval: u64) -> Self {
        let interval = initial_forget_interval.max(1);
        Self {
            entries: BTreeMap::new(),
            max_capacity,
            forget_interval: interval,
            next_forget_at: interval,
            next_seq: 0,
            evictions: 0,
        }
    }

    pub fn push(&mut self, clause: Clause) -> Result<ClauseId, CoreError> {
        self.push_with_locked(clause, &BTreeSet::new())
    }

    pub fn push_with_locked(
        &mut self,
        clause: Clause,
        locked: &BTreeSet<ClauseId>,
    ) -> Result<ClauseId, CoreError> {
        if clause.lits.is_empty() {
            return Err(CoreError::EmptyClause);
        }
        if self.max_capacity == 0 {
            return Err(CoreError::CacheCapacityZero);
        }
        if self.entries.len() >= self.max_capacity {
            let _ = self.evict_n(1, locked);
        }
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1) & ClauseId::INDEX_MASK;
        let id = ClauseId::cache(seq);
        self.entries.insert(id, clause);
        Ok(id)
    }

    pub fn evict_scheduled(&mut self, conflicts: u64) -> usize {
        self.evict_scheduled_preserving(conflicts, &BTreeSet::new())
    }

    pub fn evict_scheduled_preserving(
        &mut self,
        conflicts: u64,
        locked: &BTreeSet<ClauseId>,
    ) -> usize {
        if conflicts < self.next_forget_at {
            return 0;
        }
        let target = self.entries.len().div_ceil(2);
        let removed = if target > 0 {
            self.evict_n(target, locked)
        } else {
            0
        };
        let step = (self.forget_interval / 2).max(1);
        self.forget_interval = self.forget_interval.saturating_add(step);
        self.next_forget_at = conflicts.saturating_add(self.forget_interval);
        removed
    }

    pub fn flush_budget_below(&mut self, new_budget: u32) -> usize {
        self.flush_budget_below_preserving(new_budget, &BTreeSet::new())
    }

    pub fn flush_budget_below_preserving(
        &mut self,
        new_budget: u32,
        locked: &BTreeSet<ClauseId>,
    ) -> usize {
        let to_remove: Vec<ClauseId> = self
            .entries
            .iter()
            .filter_map(|(&id, c)| {
                if locked.contains(&id) {
                    return None;
                }
                match c.exactness {
                    Exactness::Budget(b) if b < new_budget => Some(id),
                    _ => None,
                }
            })
            .collect();
        let count = to_remove.len();
        for id in to_remove {
            self.entries.remove(&id);
        }
        self.evictions = self.evictions.saturating_add(count as u64);
        count
    }

    fn evict_n(&mut self, limit: usize, locked: &BTreeSet<ClauseId>) -> usize {
        let mut candidates: Vec<(u8, u16, ClauseId)> = self
            .entries
            .iter()
            .filter(|(id, _)| !locked.contains(id))
            .map(|(&id, c)| {
                let is_budget = u8::from(!c.exactness.is_proved());
                (is_budget, c.lbd, id)
            })
            .collect();
        // Evict budget-tainted & higher-LBD clauses first, then oldest ClauseId.
        candidates.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.cmp(&a.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        let mut removed = 0usize;
        for (_, _, id) in candidates.into_iter().take(limit) {
            if self.entries.remove(&id).is_some() {
                removed += 1;
            }
        }
        self.evictions = self.evictions.saturating_add(removed as u64);
        removed
    }

    #[must_use]
    pub fn get(&self, id: ClauseId) -> Option<&Clause> {
        self.entries.get(&id)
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
    pub fn forget_interval(&self) -> u64 {
        self.forget_interval
    }

    #[must_use]
    pub fn next_forget_at(&self) -> u64 {
        self.next_forget_at
    }

    #[must_use]
    pub fn eviction_count(&self) -> u64 {
        self.evictions
    }

    pub fn iter(&self) -> impl Iterator<Item = (ClauseId, &Clause)> + '_ {
        self.entries.iter().map(|(&id, c)| (id, c))
    }

    pub fn clear(&mut self) {
        self.evictions = self.evictions.saturating_add(self.entries.len() as u64);
        self.entries.clear();
    }
}
