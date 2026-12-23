use crate::core_mode::CoreModulationWeights;
use crate::embed::{LATENT_DIM, LatentVec};
use crate::ext_weights::{JepaExtWeights, apply_film_norm_cpu};
use crate::rich_obs::RICH_OBS_INPUT_DIM;
pub use crate::sigreg::{
    fit_orthogonal_projector, fit_pca_projector, sigreg_diagnostics_from_latents,
};
pub use crate::weights::{DenseWeights, NormWeights};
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
    pub denoiser_penalty: f32,
    pub value: f32,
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
    #[serde(default)]
    pub d_cal_linf_quantile: f32,
    #[serde(default)]
    pub core_mode: String,
    #[serde(default)]
    pub rollout_horizon: usize,
    #[serde(default)]
    pub input_noise_std: f32,
    #[serde(default)]
    pub denoiser_weight: f32,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub feas_temperature: f32,
    #[serde(default)]
    pub denoiser_head: Option<DenseWeights>,
    #[serde(default)]
    pub film_params: Option<CoreModulationWeights>,
    #[serde(default)]
    pub ext: Option<JepaExtWeights>,
}

fn gelu_scalar(x: f32) -> f32 {
    let c = (2.0f32 / std::f32::consts::PI).sqrt();
    0.5 * x * (1.0 + (c * (x + 0.044_715 * x * x * x)).tanh())
}

fn sigmoid_scalar(x: f32) -> f32 {
    1.0 / (1.0 + (-x.clamp(-30.0, 30.0)).exp())
}

pub use crate::rich_obs::pack_obs_input;

impl JepaCheckpoint {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != NEURAL_CKPT_SCHEMA {
            return Err(format!("unexpected ckpt schema `{}`", self.schema));
        }
        let a = self.arch;
        let valid_in = a.input_dim == OBS_INPUT_DIM || a.input_dim == RICH_OBS_INPUT_DIM;
        if !valid_in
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
        if let Some(ref dh) = self.denoiser_head {
            dh.validate(a.latent_dim, 1, "denoiser_head")?;
        }
        if let Some(ref fp) = self.film_params {
            fp.validate(a.latent_dim)?;
        }
        if let Some(ref ext) = self.ext {
            ext.validate(a)?;
        }
        if self.proj_w.len() != LATENT_DIM * NEURAL_LATENT_DIM {
            return Err("proj_w length mismatch".to_string());
        }
        if !self.d_cal_quantile.is_finite() || self.d_cal_quantile < 0.0 {
            return Err("invalid d_cal_quantile".to_string());
        }
        Ok(())
    }

    #[must_use]
    pub fn effective_linf_quantile(&self) -> f32 {
        if self.d_cal_linf_quantile.is_finite() && self.d_cal_linf_quantile > 0.0 {
            self.d_cal_linf_quantile
        } else {
            self.d_cal_quantile
        }
    }

    #[must_use]
    pub fn effective_feas_temp(&self) -> f32 {
        if self.feas_temperature.is_finite() && self.feas_temperature > 0.0 {
            self.feas_temperature
        } else {
            1.0
        }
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
            + self.denoiser_head.as_ref().map_or(0, lin)
            + self.film_params.as_ref().map_or(0, |f| {
                f.domain_gamma.len() + f.domain_beta.len() + lin(&f.gate_w) + lin(&f.value_w)
            })
            + self.ext.as_ref().map_or(0, JepaExtWeights::param_count)
    }

    #[must_use]
    pub fn encode_cpu(&self, obs: &[f32; OBS_INPUT_DIM]) -> [f32; NEURAL_LATENT_DIM] {
        self.encode_cpu_slice(obs, 0)
    }
    #[must_use]
    pub fn encode_cpu_domain(&self, obs: &[f32; OBS_INPUT_DIM], d: u8) -> [f32; NEURAL_LATENT_DIM] {
        self.encode_cpu_slice(obs, d)
    }
    #[must_use]
    pub fn encode_cpu_slice(&self, obs: &[f32], domain_id: u8) -> [f32; NEURAL_LATENT_DIM] {
        let h1: Vec<f32> = self
            .ln1
            .forward(&self.enc1.forward(obs))
            .into_iter()
            .map(gelu_scalar)
            .collect();
        let h2: Vec<f32> = self
            .ln2
            .forward(&self.enc2.forward(&h1))
            .into_iter()
            .zip(h1.iter())
            .map(|(v, &r)| gelu_scalar(v) + r)
            .collect();
        let mut z_vec = self.enc_out.forward(&h2);
        let film_norm = self.ext.as_ref().is_some_and(|e| e.film_norm);
        if let Some(ref fp) = self.film_params {
            z_vec = if film_norm {
                apply_film_norm_cpu(fp, &z_vec, domain_id)
            } else {
                fp.apply_cpu(&z_vec, domain_id)
            };
        }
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
        self.predict_step_cpu_domain(z, action, 0)
    }
    #[must_use]
    pub fn predict_step_cpu_domain(
        &self,
        z: &[f32; NEURAL_LATENT_DIM],
        action: usize,
        domain_id: u8,
    ) -> NeuralStepOutput {
        let mut inp = [0.0f32; NEURAL_LATENT_DIM + ACTION_DIM];
        inp[..NEURAL_LATENT_DIM].copy_from_slice(z);
        let act_vec = crate::action_codec::encode_action_vec(domain_id, action);
        inp[NEURAL_LATENT_DIM..].copy_from_slice(&act_vec);
        let h1: Vec<f32> = self
            .pln1
            .forward(&self.pred1.forward(&inp))
            .into_iter()
            .map(gelu_scalar)
            .collect();
        let h2: Vec<f32> = self
            .pln2
            .forward(&self.pred2.forward(&h1))
            .into_iter()
            .zip(h1.iter())
            .map(|(v, &r)| gelu_scalar(v) + r)
            .collect();
        let mut dz = self.pred_out.forward(&h2);
        let film_norm = self.ext.as_ref().is_some_and(|e| e.film_norm);
        if let Some(fp) = self
            .ext
            .as_ref()
            .and_then(|e| e.pred_film.as_ref())
            .or(self.film_params.as_ref())
        {
            dz = if film_norm {
                apply_film_norm_cpu(fp, &dz, domain_id)
            } else {
                fp.apply_cpu(&dz, domain_id)
            };
        }
        let mut z_next = [0.0f32; NEURAL_LATENT_DIM];
        for ((dst, &zi), &di) in z_next.iter_mut().zip(z.iter()).zip(dz.iter()) {
            *dst = zi + di;
        }
        let temp = self.effective_feas_temp();
        let (reward, feas_logit, progress_readout) = self
            .ext
            .as_ref()
            .and_then(|e| e.predict_rf_action_cpu(z, &act_vec, &z_next))
            .map_or_else(
                || {
                    let rf = self.head_rf.forward(&z_next);
                    let p: f32 = z_next[PROGRESS_SLICE_START..].iter().sum::<f32>()
                        / (NEURAL_LATENT_DIM - PROGRESS_SLICE_START) as f32;
                    (rf[0], rf[1], sigmoid_scalar(p))
                },
                |[r, f, p]| (r, f, sigmoid_scalar(p)),
            );
        NeuralStepOutput {
            z_next,
            reward,
            feasibility_prob: sigmoid_scalar(feas_logit / temp),
            progress_readout,
            denoiser_penalty: self
                .denoiser_head
                .as_ref()
                .map_or(0.0, |dh| dh.forward(&z_next)[0].max(0.0)),
            value: self
                .ext
                .as_ref()
                .and_then(|e| e.predict_value_cpu(&z_next))
                .unwrap_or(0.0),
        }
    }
    #[must_use]
    pub fn domain_mu_prior_cell(&self, domain_id: u8) -> LatentVec {
        let mu = self
            .ext
            .as_ref()
            .and_then(|e| e.domain_mu_prior(domain_id))
            .unwrap_or([0.0f32; NEURAL_LATENT_DIM]);
        self.project_to_cell(&mu)
    }
    #[must_use]
    pub fn predict_policy_cpu(
        &self,
        z: &[f32; NEURAL_LATENT_DIM],
        domain_id: u8,
    ) -> Option<Vec<f32>> {
        self.ext
            .as_ref()
            .and_then(|e| e.predict_policy_cpu(z, domain_id))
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

    /// Deterministically initialized random checkpoint for the `UNTRAINED` control.
    #[must_use]
    pub fn untrained_seeded(arch: NeuralArchConfig, seed: u64) -> Self {
        crate::core_mode::build_untrained_checkpoint(arch, seed)
    }
}
