use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DenseWeights {
    pub rows: usize,
    pub cols: usize,
    pub weight: Vec<f32>,
    pub bias: Vec<f32>,
}

impl DenseWeights {
    pub fn validate(
        &self,
        expected_rows: usize,
        expected_cols: usize,
        tag: &str,
    ) -> Result<(), String> {
        if self.rows != expected_rows || self.cols != expected_cols {
            return Err(format!(
                "{tag}: shape mismatch ({}x{} != {}x{})",
                self.rows, self.cols, expected_rows, expected_cols
            ));
        }
        if self.weight.len() != self.rows * self.cols || self.bias.len() != self.cols {
            return Err(format!("{tag}: parameter len mismatch"));
        }
        if !self
            .weight
            .iter()
            .chain(self.bias.iter())
            .all(|v| v.is_finite())
        {
            return Err(format!("{tag}: non-finite parameter"));
        }
        Ok(())
    }

    #[must_use]
    pub fn forward(&self, x: &[f32]) -> Vec<f32> {
        let mut out = self.bias.clone();
        for (r, &xr) in x.iter().enumerate().take(self.rows) {
            let row = &self.weight[r * self.cols..(r + 1) * self.cols];
            for (dst, &w) in out.iter_mut().zip(row.iter()) {
                *dst += xr * w;
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormWeights {
    pub gamma: Vec<f32>,
    pub beta: Vec<f32>,
}

impl NormWeights {
    pub fn validate(&self, dim: usize, tag: &str) -> Result<(), String> {
        if self.gamma.len() != dim || self.beta.len() != dim {
            return Err(format!("{tag}: norm len mismatch"));
        }
        if !self
            .gamma
            .iter()
            .chain(self.beta.iter())
            .all(|v| v.is_finite())
        {
            return Err(format!("{tag}: non-finite norm parameter"));
        }
        Ok(())
    }

    #[must_use]
    pub fn forward(&self, x: &[f32]) -> Vec<f32> {
        let n = x.len().max(1) as f32;
        let mean = x.iter().copied().sum::<f32>() / n;
        let var = x.iter().map(|&v| (v - mean) * (v - mean)).sum::<f32>() / n;
        let inv_std = 1.0 / (var + 1e-5).sqrt();
        x.iter()
            .enumerate()
            .map(|(i, &v)| (v - mean) * inv_std * self.gamma[i] + self.beta[i])
            .collect()
    }
}
