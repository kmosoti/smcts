use std::collections::{BTreeMap, BTreeSet};

use smcts_core::provenance::{AtomKind, PredicateArena};
use smcts_core::types::{CellId, VarId};

use crate::BridgeError;

pub const CELL_DIM: usize = 24;
pub const D_MAX: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HyperCell {
    pub id: CellId,
    pub lo: [f32; CELL_DIM],
    pub hi: [f32; CELL_DIM],
    pub depth: u8,
    pub split_dim: Option<u8>,
}

impl HyperCell {
    #[must_use]
    pub fn unit_hypercube(id: CellId) -> Self {
        Self {
            id,
            lo: [0.0; CELL_DIM],
            hi: [1.0; CELL_DIM],
            depth: 0,
            split_dim: None,
        }
    }

    #[must_use]
    pub fn contains(&self, point: &[f32; CELL_DIM]) -> bool {
        for (i, &p) in point.iter().enumerate() {
            if !p.is_finite() {
                return false;
            }
            let lo = self.lo[i].min(self.hi[i]);
            let hi = self.lo[i].max(self.hi[i]);
            if p < lo || p > hi {
                return false;
            }
        }
        true
    }

    #[must_use]
    pub fn dist_to_point(&self, point: &[f32; CELL_DIM]) -> f32 {
        let mut sq_sum = 0.0f32;
        for (i, &p) in point.iter().enumerate() {
            let lo = self.lo[i].min(self.hi[i]);
            let hi = self.lo[i].max(self.hi[i]);
            let d = if p < lo {
                lo - p
            } else if p > hi {
                p - hi
            } else {
                0.0
            };
            sq_sum += d * d;
        }
        sq_sum.sqrt()
    }

    #[must_use]
    pub fn midpoint(&self, dim: usize) -> f32 {
        if dim >= CELL_DIM {
            return 0.0;
        }
        let lo = self.lo[dim].min(self.hi[dim]);
        let hi = self.lo[dim].max(self.hi[dim]);
        lo + 0.5 * (hi - lo)
    }

    pub fn bisect(
        &self,
        dim: usize,
        left_id: CellId,
        right_id: CellId,
    ) -> Result<(Self, Self), BridgeError> {
        if dim >= CELL_DIM {
            return Err(BridgeError::DimensionOutOfBounds { dim, max: CELL_DIM });
        }
        if self.depth >= D_MAX {
            return Err(BridgeError::MaxDepthReached {
                depth: self.depth,
                max_depth: D_MAX,
            });
        }
        let mid = self.midpoint(dim);
        let mut left_lo = self.lo;
        let mut left_hi = self.hi;
        let mut right_lo = self.lo;
        let mut right_hi = self.hi;
        let lo = self.lo[dim].min(self.hi[dim]);
        let hi = self.lo[dim].max(self.hi[dim]);
        left_lo[dim] = lo;
        left_hi[dim] = mid;
        right_lo[dim] = mid;
        right_hi[dim] = hi;

        let next_depth = self.depth.saturating_add(1);
        let split_dim = Some(dim as u8);
        Ok((
            Self {
                id: left_id,
                lo: left_lo,
                hi: left_hi,
                depth: next_depth,
                split_dim,
            },
            Self {
                id: right_id,
                lo: right_lo,
                hi: right_hi,
                depth: next_depth,
                split_dim,
            },
        ))
    }

    #[must_use]
    pub fn widen(&self, margin: f32) -> Self {
        let m = if margin.is_finite() {
            margin.max(0.0)
        } else {
            0.0
        };
        let mut lo = [0.0f32; CELL_DIM];
        let mut hi = [0.0f32; CELL_DIM];
        for i in 0..CELL_DIM {
            let a = self.lo[i].min(self.hi[i]);
            let b = self.lo[i].max(self.hi[i]);
            lo[i] = a - m;
            hi[i] = b + m;
        }
        Self {
            id: self.id,
            lo,
            hi,
            depth: self.depth,
            split_dim: self.split_dim,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CellRegistry {
    cells: BTreeMap<CellId, HyperCell>,
    allocated: Vec<CellId>,
    active: BTreeSet<CellId>,
}

impl CellRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn allocate_id(&mut self) -> CellId {
        let next_from_map = self
            .cells
            .last_key_value()
            .map_or(0, |(k, _)| k.0.saturating_add(1));
        let next_from_vec = self.allocated.len() as u32;
        let id = CellId(next_from_map.max(next_from_vec));
        self.allocated.push(id);
        id
    }

    pub fn register_cell(&mut self, cell: HyperCell, arena: &mut PredicateArena) -> VarId {
        if !self.cells.contains_key(&cell.id) && !self.allocated.contains(&cell.id) {
            self.allocated.push(cell.id);
        }
        self.cells.insert(cell.id, cell);
        self.active.insert(cell.id);
        arena.register(AtomKind::Cell(cell.id))
    }

    pub fn register_unit_hypercube(&mut self, arena: &mut PredicateArena) -> (HyperCell, VarId) {
        let id = self.allocate_id();
        let cell = HyperCell::unit_hypercube(id);
        let var = self.register_cell(cell, arena);
        (cell, var)
    }

    pub fn split_and_register(
        &mut self,
        parent_id: CellId,
        dim: usize,
        arena: &mut PredicateArena,
    ) -> Result<(HyperCell, HyperCell, VarId, VarId), BridgeError> {
        let parent = self
            .cells
            .get(&parent_id)
            .copied()
            .ok_or(BridgeError::UnknownCell(parent_id))?;
        let left_id = self.allocate_id();
        let right_id = self.allocate_id();
        let (left, right) = parent.bisect(dim, left_id, right_id)?;
        let (left_var, right_var) = self.apply_split(parent_id, left, right, arena)?;
        Ok((left, right, left_var, right_var))
    }

    pub fn apply_split(
        &mut self,
        parent_id: CellId,
        left: HyperCell,
        right: HyperCell,
        arena: &mut PredicateArena,
    ) -> Result<(VarId, VarId), BridgeError> {
        if !self.cells.contains_key(&parent_id) {
            return Err(BridgeError::UnknownCell(parent_id));
        }
        self.active.remove(&parent_id);
        let left_var = self.register_cell(left, arena);
        let right_var = self.register_cell(right, arena);
        Ok((left_var, right_var))
    }

    pub fn sync_arena(&self, arena: &mut PredicateArena) {
        for &id in &self.active {
            arena.register(AtomKind::Cell(id));
        }
    }

    pub fn deactivate(&mut self, id: CellId) -> bool {
        self.active.remove(&id)
    }

    #[must_use]
    pub fn get(&self, id: CellId) -> Option<&HyperCell> {
        self.cells.get(&id)
    }

    #[must_use]
    pub fn is_active(&self, id: CellId) -> bool {
        self.active.contains(&id)
    }

    #[must_use]
    pub fn active_cells(&self) -> Vec<&HyperCell> {
        self.active
            .iter()
            .filter_map(|id| self.cells.get(id))
            .collect()
    }

    #[must_use]
    pub fn active_ids(&self) -> Vec<CellId> {
        self.active.iter().copied().collect()
    }

    #[must_use]
    pub fn allocated_count(&self) -> usize {
        self.allocated.len()
    }

    #[must_use]
    pub fn active_count(&self) -> usize {
        self.active.len()
    }
}
