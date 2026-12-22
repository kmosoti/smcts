use crate::BridgeError;
use crate::cell::{CELL_DIM, HyperCell};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConformalCalibrator {
    pub delta: f32,
    pub horizon: usize,
    pub quantile: f32,
}

impl ConformalCalibrator {
    pub fn calibrate(residuals: &[f32], delta: f32, horizon: usize) -> Result<Self, BridgeError> {
        if residuals.is_empty() {
            return Err(BridgeError::EmptyResiduals);
        }
        if !delta.is_finite() || delta <= 0.0 || delta >= 1.0 {
            return Err(BridgeError::InvalidDelta);
        }
        let mut sorted = Vec::with_capacity(residuals.len());
        for &r in residuals {
            if !r.is_finite() || r < 0.0 {
                return Err(BridgeError::InvalidResidual);
            }
            sorted.push(r);
        }
        sorted.sort_by(f32::total_cmp);

        let delta_bar = (delta / horizon.max(1) as f32).clamp(1e-4, 0.99);
        let n = sorted.len();
        let rank = ((n + 1) as f32 * (1.0 - delta_bar)).ceil() as usize;
        let idx = rank.saturating_sub(1).min(n - 1);
        let quantile = sorted[idx];

        Ok(Self {
            delta,
            horizon,
            quantile,
        })
    }

    #[must_use]
    pub fn delta_bar(&self) -> f32 {
        (self.delta / self.horizon.max(1) as f32).clamp(1e-4, 0.99)
    }

    #[must_use]
    pub fn widen_cell(&self, cell: &HyperCell) -> HyperCell {
        cell.widen(self.quantile)
    }

    #[must_use]
    pub fn is_point_outside_cells(
        &self,
        point: &[f32; CELL_DIM],
        unsafe_cells: &[HyperCell],
    ) -> bool {
        unsafe_cells
            .iter()
            .all(|cell| !self.widen_cell(cell).contains(point))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConformalSchedule {
    pub base_quantile: f32,
    pub base_budget: u32,
    pub min_scale: f32,
}

impl ConformalSchedule {
    #[must_use]
    pub fn fixed(base_quantile: f32) -> Self {
        let q = if base_quantile.is_finite() {
            base_quantile.max(0.0)
        } else {
            0.0
        };
        Self {
            base_quantile: q,
            base_budget: 64,
            min_scale: 1.0,
        }
    }

    #[must_use]
    pub fn budget_annealed(base_quantile: f32, base_budget: u32, min_scale: f32) -> Self {
        let q = if base_quantile.is_finite() {
            base_quantile.max(0.0)
        } else {
            0.0
        };
        let floor = if min_scale.is_finite() {
            min_scale.clamp(0.05, 1.0)
        } else {
            0.5
        };
        Self {
            base_quantile: q,
            base_budget: base_budget.max(1),
            min_scale: floor,
        }
    }

    #[must_use]
    pub fn radius_for_budget(&self, budget: u32) -> f32 {
        if budget <= self.base_budget || self.min_scale >= 1.0 {
            return self.base_quantile;
        }
        let ratio = (self.base_budget as f32 / budget as f32).sqrt();
        self.base_quantile * ratio.clamp(self.min_scale, 1.0)
    }
}
