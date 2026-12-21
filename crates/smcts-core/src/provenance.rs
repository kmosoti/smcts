use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::types::{
    ActionId, CellId, ClauseId, CoreError, DecisionLevel, Exactness, FluentId, Lit, Stage, VarId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AtomKind {
    Fluent(Stage, FluentId),
    Action(Stage, ActionId),
    Cell(CellId),
    AuxMutex(Stage, u16),
}

#[derive(Debug, Clone, Default)]
pub struct PredicateArena {
    to_var: BTreeMap<AtomKind, VarId>,
    atoms: Vec<AtomKind>,
}

impl PredicateArena {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, kind: AtomKind) -> VarId {
        if let Some(&existing) = self.to_var.get(&kind) {
            return existing;
        }
        let id = VarId(self.atoms.len() as u32);
        self.atoms.push(kind);
        self.to_var.insert(kind, id);
        id
    }

    #[must_use]
    pub fn get(&self, kind: AtomKind) -> Option<VarId> {
        self.to_var.get(&kind).copied()
    }

    #[must_use]
    pub fn kind(&self, var: VarId) -> Option<AtomKind> {
        self.atoms.get(var.index()).copied()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.atoms.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.atoms.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (VarId, AtomKind)> + '_ {
        self.atoms
            .iter()
            .enumerate()
            .map(|(i, &kind)| (VarId(i as u32), kind))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Decision,
    Propagated(ClauseId),
    CellRefutation(CellId),
    Assumption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VarProvenance {
    pub assigned: Option<bool>,
    pub level: DecisionLevel,
    pub trail_pos: usize,
    pub reason: Reason,
    pub exactness: Exactness,
}

impl Default for VarProvenance {
    fn default() -> Self {
        Self {
            assigned: None,
            level: DecisionLevel::ZERO,
            trail_pos: usize::MAX,
            reason: Reason::Assumption,
            exactness: Exactness::Proved,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProvenanceDag {
    records: Vec<VarProvenance>,
}

impl ProvenanceDag {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn ensure_var(&mut self, var: VarId) {
        let needed = var.index().saturating_add(1);
        if self.records.len() < needed {
            self.records.resize(needed, VarProvenance::default());
        }
    }

    pub fn sync_with_arena(&mut self, arena: &PredicateArena) {
        if self.records.len() < arena.len() {
            self.records.resize(arena.len(), VarProvenance::default());
        }
    }

    #[must_use]
    pub fn is_registered(&self, var: VarId) -> bool {
        var.index() < self.records.len()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn assign(
        &mut self,
        lit: Lit,
        level: DecisionLevel,
        trail_pos: usize,
        reason: Reason,
        exactness: Exactness,
    ) -> Result<(), CoreError> {
        let var = lit.var();
        let rec = self
            .records
            .get_mut(var.index())
            .ok_or(CoreError::UnregisteredVar(var))?;
        if rec.assigned.is_some() {
            return Err(CoreError::DuplicateAssignment(var));
        }
        rec.assigned = Some(lit.is_pos());
        rec.level = level;
        rec.trail_pos = trail_pos;
        rec.reason = reason;
        rec.exactness = exactness;
        Ok(())
    }

    pub fn unassign(&mut self, var: VarId) {
        if let Some(rec) = self.records.get_mut(var.index()) {
            rec.assigned = None;
            rec.level = DecisionLevel::ZERO;
            rec.trail_pos = usize::MAX;
            rec.reason = Reason::Assumption;
            rec.exactness = Exactness::Proved;
        }
    }

    pub fn set_trail_pos(&mut self, var: VarId, trail_pos: usize) -> Result<(), CoreError> {
        let rec = self
            .records
            .get_mut(var.index())
            .ok_or(CoreError::UnregisteredVar(var))?;
        rec.trail_pos = trail_pos;
        Ok(())
    }

    #[must_use]
    pub fn get(&self, var: VarId) -> Option<&VarProvenance> {
        self.records.get(var.index())
    }

    #[must_use]
    pub fn eval_lit(&self, lit: Lit) -> Option<bool> {
        self.records
            .get(lit.var().index())
            .and_then(|r| r.assigned)
            .map(|val| lit.satisfied_by(val))
    }

    pub fn verify_registered_lit(&self, arena: &PredicateArena, lit: Lit) -> Result<(), CoreError> {
        let var = lit.var();
        if arena.kind(var).is_none() || !self.is_registered(var) {
            return Err(CoreError::UnregisteredVar(var));
        }
        Ok(())
    }
}
