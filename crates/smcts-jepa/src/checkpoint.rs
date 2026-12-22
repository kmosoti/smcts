use crate::embed::{LATENT_DIM, LatentVec};
pub use crate::sigreg::{fit_orthogonal_projector, sigreg_diagnostics_from_latents};
use serde::{Deserialize, Serialize};

pub const NEURAL_CKPT_SCHEMA: &str = "smcts.jepa.ckpt.v1";
pub const NEURAL_LATENT_DIM: usize = 64;
pub const OBS_INPUT_DIM: usize = LATENT_DIM + 25;
pub const ACTION_DIM: usize = 17;
pub const PROGRESS_SLICE_START: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NeuralArchConfig {
    pub input_dim: usize,
    pub hidden_dim: usize,
    pub latent_dim: usize,
    pub action_dim: usize,
}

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
        if self.weight.len() != self.rows * self.cols {
            return Err(format!("{tag}: weight len mismatch"));
        }
        if self.bias.len() != self.cols {
            return Err(format!("{tag}: bias len mismatch"));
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

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SigRegNormStats {
    pub mean_norm: f32,
    pub std_norm: f32,
    pub p95_norm: f32,
    pub p99_norm: f32,
    pub epps_pulley_stat: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeuralStepOutput {
    pub z_next: [f32; NEURAL_LATENT_DIM],
    pub reward: f32,
    pub feasibility_prob: f32,
    pub progress_readout: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JepaCheckpoint {
    pub schema: String,
    pub arch: NeuralArchConfig,
    pub enc1: DenseWeights,
    pub ln1: NormWeights,
    pub enc2: DenseWeights,
    pub ln2: NormWeights,
    pub enc_out: DenseWeights,
    pub pred1: DenseWeights,
    pub pln1: NormWeights,
    pub pred2: DenseWeights,
    pub pln2: NormWeights,
    pub pred_out: DenseWeights,
    pub head_rf: DenseWeights,
    pub proj_w: Vec<f32>,
    pub proj_lo: LatentVec,
    pub proj_hi: LatentVec,
    pub d_cal_quantile: f32,
    pub d_cal_residuals_count: usize,
    pub sigreg_stats: SigRegNormStats,
}

fn gelu_scalar(x: f32) -> f32 {
    let c = (2.0f32 / std::f32::consts::PI).sqrt();
    0.5 * x * (1.0 + (c * (x + 0.044_715 * x * x * x)).tanh())
}

fn sigmoid_scalar(x: f32) -> f32 {
    1.0 / (1.0 + (-x.clamp(-30.0, 30.0)).exp())
}

#[must_use]
pub fn pack_obs_input(obs_features: &LatentVec, local_patch: &[u8]) -> [f32; OBS_INPUT_DIM] {
    let mut out = [0.0f32; OBS_INPUT_DIM];
    for (dst, &src) in out.iter_mut().take(LATENT_DIM).zip(obs_features.iter()) {
        *dst = if src.is_finite() {
            src.clamp(-4.0, 4.0)
        } else {
            0.0
        };
    }
    for (i, &tile) in local_patch.iter().take(25).enumerate() {
        out[LATENT_DIM + i] = f32::from(tile.min(13)) / 13.0;
    }
    out
}

impl JepaCheckpoint {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != NEURAL_CKPT_SCHEMA {
            return Err(format!("unexpected ckpt schema `{}`", self.schema));
        }
        let a = self.arch;
        if a.input_dim != OBS_INPUT_DIM
            || a.latent_dim != NEURAL_LATENT_DIM
            || a.action_dim != ACTION_DIM
            || a.hidden_dim == 0
        {
            return Err(format!("invalid arch config: {a:?}"));
        }
        self.enc1.validate(a.input_dim, a.hidden_dim, "enc1")?;
        self.ln1.validate(a.hidden_dim, "ln1")?;
        self.enc2.validate(a.hidden_dim, a.hidden_dim, "enc2")?;
        self.ln2.validate(a.hidden_dim, "ln2")?;
        self.enc_out
            .validate(a.hidden_dim, a.latent_dim, "enc_out")?;
        self.pred1
            .validate(a.latent_dim + a.action_dim, a.hidden_dim, "pred1")?;
        self.pln1.validate(a.hidden_dim, "pln1")?;
        self.pred2.validate(a.hidden_dim, a.hidden_dim, "pred2")?;
        self.pln2.validate(a.hidden_dim, "pln2")?;
        self.pred_out
            .validate(a.hidden_dim, a.latent_dim, "pred_out")?;
        self.head_rf.validate(a.latent_dim, 2, "head_rf")?;
        if self.proj_w.len() != LATENT_DIM * NEURAL_LATENT_DIM {
            return Err("proj_w length mismatch".to_string());
        }
        if !self.d_cal_quantile.is_finite() || self.d_cal_quantile < 0.0 {
            return Err("invalid d_cal_quantile".to_string());
        }
        Ok(())
    }

    #[must_use]
    pub fn param_count(&self) -> usize {
        let lin = |d: &DenseWeights| d.weight.len() + d.bias.len();
        let norm = |n: &NormWeights| n.gamma.len() + n.beta.len();
        lin(&self.enc1)
            + norm(&self.ln1)
            + lin(&self.enc2)
            + norm(&self.ln2)
            + lin(&self.enc_out)
            + lin(&self.pred1)
            + norm(&self.pln1)
            + lin(&self.pred2)
            + norm(&self.pln2)
            + lin(&self.pred_out)
            + lin(&self.head_rf)
    }

    #[must_use]
    pub fn encode_cpu(&self, obs: &[f32; OBS_INPUT_DIM]) -> [f32; NEURAL_LATENT_DIM] {
        let h1: Vec<f32> = self
            .ln1
            .forward(&self.enc1.forward(obs))
            .into_iter()
            .map(gelu_scalar)
            .collect();
        let h2_raw = self.ln2.forward(&self.enc2.forward(&h1));
        let h2: Vec<f32> = h2_raw
            .into_iter()
            .zip(h1.iter())
            .map(|(v, &r)| gelu_scalar(v) + r)
            .collect();
        let z_vec = self.enc_out.forward(&h2);
        let mut z = [0.0f32; NEURAL_LATENT_DIM];
        for (dst, &src) in z.iter_mut().zip(z_vec.iter()) {
            *dst = src;
        }
        z
    }

    #[must_use]
    pub fn predict_step_cpu(
        &self,
        z: &[f32; NEURAL_LATENT_DIM],
        action: usize,
    ) -> NeuralStepOutput {
        let mut inp = [0.0f32; NEURAL_LATENT_DIM + ACTION_DIM];
        inp[..NEURAL_LATENT_DIM].copy_from_slice(z);
        inp[NEURAL_LATENT_DIM + (action % ACTION_DIM)] = 1.0;

        let h1: Vec<f32> = self
            .pln1
            .forward(&self.pred1.forward(&inp))
            .into_iter()
            .map(gelu_scalar)
            .collect();
        let h2_raw = self.pln2.forward(&self.pred2.forward(&h1));
        let h2: Vec<f32> = h2_raw
            .into_iter()
            .zip(h1.iter())
            .map(|(v, &r)| gelu_scalar(v) + r)
            .collect();
        let dz = self.pred_out.forward(&h2);
        let mut z_next = [0.0f32; NEURAL_LATENT_DIM];
        for ((dst, &zi), &di) in z_next.iter_mut().zip(z.iter()).zip(dz.iter()) {
            *dst = zi + di;
        }
        let rf = self.head_rf.forward(&z_next);
        let prog = z_next[PROGRESS_SLICE_START..NEURAL_LATENT_DIM]
            .iter()
            .copied()
            .sum::<f32>()
            / (NEURAL_LATENT_DIM - PROGRESS_SLICE_START) as f32;
        NeuralStepOutput {
            z_next,
            reward: rf[0],
            feasibility_prob: sigmoid_scalar(rf[1]),
            progress_readout: sigmoid_scalar(prog),
        }
    }

    #[must_use]
    pub fn project_to_cell(&self, z: &[f32; NEURAL_LATENT_DIM]) -> LatentVec {
        let mut out = [0.0f32; LATENT_DIM];
        for (row_idx, slot) in out.iter_mut().enumerate() {
            let row = &self.proj_w[row_idx * NEURAL_LATENT_DIM..(row_idx + 1) * NEURAL_LATENT_DIM];
            let dot: f32 = row.iter().zip(z.iter()).map(|(&a, &b)| a * b).sum();
            let span = (self.proj_hi[row_idx] - self.proj_lo[row_idx]).max(1e-4);
            *slot = ((dot - self.proj_lo[row_idx]) / span).clamp(0.0, 1.0);
        }
        out
    }
}
