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
