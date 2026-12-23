use crate::action_codec::{ZENDO_MOVE_COUNT, domain_action_count};
use crate::checkpoint::{ACTION_DIM, NEURAL_LATENT_DIM, NeuralArchConfig};
use crate::core_mode::{CoreModulationWeights, DOMAIN_ZENDO, NUM_DOMAINS};
use crate::weights::DenseWeights;
use serde::{Deserialize, Serialize};

pub const VALUE_HIDDEN_DIM: usize = 128;
pub const POLICY_HIDDEN_DIM: usize = 128;
pub const POLICY_ACTION_DIM: usize = ZENDO_MOVE_COUNT;
pub const RF_ACTION_INPUT_DIM: usize = NEURAL_LATENT_DIM * 2 + ACTION_DIM;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MlpHeadWeights {
    pub w1: DenseWeights,
    pub w2: DenseWeights,
}

impl MlpHeadWeights {
    pub fn validate(&self, in_dim: usize, out_dim: usize, name: &str) -> Result<(), String> {
        if self.w1.cols == 0 {
            return Err(format!("{name}.w1 hidden dim must be > 0"));
        }
        self.w1
            .validate(in_dim, self.w1.cols, &format!("{name}.w1"))?;
        self.w2
            .validate(self.w1.cols, out_dim, &format!("{name}.w2"))?;
        Ok(())
    }

    #[must_use]
    pub fn param_count(&self) -> usize {
        self.w1.weight.len() + self.w1.bias.len() + self.w2.weight.len() + self.w2.bias.len()
    }

    #[must_use]
    pub fn forward_gelu_cpu(&self, x: &[f32]) -> Vec<f32> {
        let h: Vec<f32> = self.w1.forward(x).into_iter().map(gelu_scalar).collect();
        self.w2.forward(&h)
    }
}

/// Optional Phase 1-B architectural extensions attached to `JepaCheckpoint`:
/// - Separated, RMS-normalized FiLM predictor adapter (`pred_film` + `film_norm`) curing `EM-010`
/// - Action-conditioned transition head `head_rf_action(z_curr, a, z_next) -> [reward, feas, prog]`
/// - Value Critic `V(z)` and Policy Prior `pi(a|z)` MLP heads
/// - Per-domain empirical latent prior centroids (`mu_prior_crafter`, `mu_prior_zendo`)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JepaExtWeights {
    #[serde(default)]
    pub pred_film: Option<CoreModulationWeights>,
    #[serde(default)]
    pub film_norm: bool,
    #[serde(default)]
    pub head_rf_action: Option<DenseWeights>,
    #[serde(default)]
    pub head_value: Option<MlpHeadWeights>,
    #[serde(default)]
    pub head_policy: Option<MlpHeadWeights>,
    #[serde(default = "zero_latent")]
    pub mu_prior_crafter: Vec<f32>,
    #[serde(default = "zero_latent")]
    pub mu_prior_zendo: Vec<f32>,
    #[serde(default)]
    pub has_domain_mu_prior: bool,
}

fn zero_latent() -> Vec<f32> {
    vec![0.0; NEURAL_LATENT_DIM]
}

impl Default for JepaExtWeights {
    fn default() -> Self {
        Self {
            pred_film: None,
            film_norm: false,
            head_rf_action: None,
            head_value: None,
            head_policy: None,
            mu_prior_crafter: zero_latent(),
            mu_prior_zendo: zero_latent(),
            has_domain_mu_prior: false,
        }
    }
}

#[inline]
fn gelu_scalar(x: f32) -> f32 {
    let c = (2.0f32 / std::f32::consts::PI).sqrt();
    0.5 * x * (1.0 + (c * (x + 0.044_715 * x * x * x)).tanh())
}

#[inline]
fn sigmoid_scalar(x: f32) -> f32 {
    1.0 / (1.0 + (-x.clamp(-30.0, 30.0)).exp())
}

/// Bounded RMS-normalized FiLM + gated residual (`film + sigmoid(g) * val`), preventing
/// quadratic norm explosion (`EM-010`) during multi-step rollouts.
#[must_use]
pub fn apply_film_norm_cpu(w: &CoreModulationWeights, z: &[f32], domain_id: u8) -> Vec<f32> {
    let d = w.latent_dim;
    let dom = usize::from(domain_id) % NUM_DOMAINS;
    let off = dom * d;
    let ms = z.iter().take(d).map(|&v| v * v).sum::<f32>() / (d.max(1) as f32);
    let inv_rms = 1.0 / (ms + 1e-5).sqrt();
    let film: Vec<f32> = z
        .iter()
        .enumerate()
        .take(d)
        .map(|(i, &v)| {
            let g = w.domain_gamma[off + i].clamp(0.25, 2.0);
            let b = w.domain_beta[off + i].clamp(-2.0, 2.0);
            (v * inv_rms) * g + b
        })
        .collect();
    let gate = w.gate_w.forward(&film);
    let val = w.value_w.forward(&film);
    z.iter()
        .take(d)
        .zip(gate.iter().zip(val.iter()))
        .map(|(&zi, (&g, &v))| zi + sigmoid_scalar(g) * v.clamp(-4.0, 4.0))
        .collect()
}

impl JepaExtWeights {
    pub fn validate(&self, arch: NeuralArchConfig) -> Result<(), String> {
        if let Some(ref pf) = self.pred_film {
            pf.validate(arch.latent_dim)?;
        }
        if let Some(ref hrf) = self.head_rf_action {
            hrf.validate(
                arch.latent_dim * 2 + arch.action_dim,
                3,
                "ext.head_rf_action",
            )?;
        }
        if let Some(ref hv) = self.head_value {
            hv.validate(arch.latent_dim, 1, "ext.head_value")?;
        }
        if let Some(ref hp) = self.head_policy {
            hp.validate(arch.latent_dim, POLICY_ACTION_DIM, "ext.head_policy")?;
        }
        if self.has_domain_mu_prior
            && (self.mu_prior_crafter.len() != NEURAL_LATENT_DIM
                || self.mu_prior_zendo.len() != NEURAL_LATENT_DIM)
        {
            return Err("domain mu_prior dim mismatch".to_string());
        }
        if self.mu_prior_crafter.iter().any(|v| !v.is_finite())
            || self.mu_prior_zendo.iter().any(|v| !v.is_finite())
        {
            return Err("non-finite domain mu_prior".to_string());
        }
        Ok(())
    }

    #[must_use]
    pub fn param_count(&self) -> usize {
        let lin = |d: &DenseWeights| d.weight.len() + d.bias.len();
        self.pred_film.as_ref().map_or(0, |f| {
            f.domain_gamma.len() + f.domain_beta.len() + lin(&f.gate_w) + lin(&f.value_w)
        }) + self.head_rf_action.as_ref().map_or(0, lin)
            + self
                .head_value
                .as_ref()
                .map_or(0, MlpHeadWeights::param_count)
            + self
                .head_policy
                .as_ref()
                .map_or(0, MlpHeadWeights::param_count)
    }

    #[must_use]
    pub fn predict_rf_action_cpu(
        &self,
        z_curr: &[f32; NEURAL_LATENT_DIM],
        act_vec: &[f32; ACTION_DIM],
        z_next: &[f32; NEURAL_LATENT_DIM],
    ) -> Option<[f32; 3]> {
        let head = self.head_rf_action.as_ref()?;
        let mut inp = [0.0f32; RF_ACTION_INPUT_DIM];
        inp[..NEURAL_LATENT_DIM].copy_from_slice(z_curr);
        inp[NEURAL_LATENT_DIM..NEURAL_LATENT_DIM + ACTION_DIM].copy_from_slice(act_vec);
        inp[NEURAL_LATENT_DIM + ACTION_DIM..].copy_from_slice(z_next);
        let out = head.forward(&inp);
        Some([out[0], out[1], out[2]])
    }

    #[must_use]
    pub fn predict_value_cpu(&self, z: &[f32; NEURAL_LATENT_DIM]) -> Option<f32> {
        let hv = self.head_value.as_ref()?;
        Some(hv.forward_gelu_cpu(z)[0])
    }

    #[must_use]
    pub fn predict_policy_cpu(
        &self,
        z: &[f32; NEURAL_LATENT_DIM],
        domain_id: u8,
    ) -> Option<Vec<f32>> {
        let hp = self.head_policy.as_ref()?;
        let n = domain_action_count(domain_id).min(POLICY_ACTION_DIM);
        let logits = hp.forward_gelu_cpu(z);
        Some(logits[..n].to_vec())
    }

    #[must_use]
    pub fn domain_mu_prior(&self, domain_id: u8) -> Option<[f32; NEURAL_LATENT_DIM]> {
        if !self.has_domain_mu_prior {
            return None;
        }
        let src = if domain_id == DOMAIN_ZENDO {
            &self.mu_prior_zendo
        } else {
            &self.mu_prior_crafter
        };
        if src.len() != NEURAL_LATENT_DIM {
            return None;
        }
        let mut out = [0.0f32; NEURAL_LATENT_DIM];
        out.copy_from_slice(src);
        Some(out)
    }
}
