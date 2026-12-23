use crate::action_codec::domain_action_count;
use crate::checkpoint::{
    ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralStepOutput, OBS_INPUT_DIM,
    PROGRESS_SLICE_START,
};
use crate::ext_weights::POLICY_ACTION_DIM;
use crate::neural_burn::{NeuralJepaModel, domain_onehot_tensor, select_device};
use crate::neural_codec::tensor_to_f32;
use burn::prelude::*;
use burn::tensor::TensorData;
use burn::tensor::activation::sigmoid;

pub struct GpuRolloutSummary {
    pub z_end: Vec<[f32; NEURAL_LATENT_DIM]>,
    pub rew_sums: Vec<f32>,
    pub step_rew_sums: Vec<f32>,
    pub phi_end: Vec<f32>,
    pub min_feas: Vec<f32>,
    pub log_feas_sums: Vec<f32>,
    pub value_end: Vec<f32>,
    pub den_sums: Vec<f32>,
    pub ood_flags: Vec<bool>,
}

pub struct NeuralBurnRuntime {
    model: NeuralJepaModel,
    device: Device,
    input_dim: usize,
    use_cuda: bool,
    has_denoiser: bool,
    has_film: bool,
    film_norm: bool,
    has_rf_action: bool,
    has_value: bool,
    has_policy: bool,
    feas_temp: f32,
}

#[inline]
fn sig_f32(x: f32) -> f32 {
    1.0 / (1.0 + (-x.clamp(-30.0, 30.0)).exp())
}

impl NeuralBurnRuntime {
    pub fn from_checkpoint(ckpt: &JepaCheckpoint, use_cuda: bool) -> Result<Self, String> {
        let device = select_device(use_cuda, false);
        let model = NeuralJepaModel::from_checkpoint(ckpt, &device)?;
        let ext = ckpt.ext.as_ref();
        Ok(Self {
            model,
            device,
            input_dim: ckpt.arch.input_dim,
            use_cuda,
            has_denoiser: ckpt.denoiser_head.is_some(),
            has_film: ckpt.film_params.is_some(),
            film_norm: ext.is_some_and(|e| e.film_norm),
            has_rf_action: ext.is_some_and(|e| e.head_rf_action.is_some()),
            has_value: ext.is_some_and(|e| e.head_value.is_some()),
            has_policy: ext.is_some_and(|e| e.head_policy.is_some()),
            feas_temp: ckpt.effective_feas_temp(),
        })
    }

    #[must_use]
    pub const fn is_cuda(&self) -> bool {
        self.use_cuda && cfg!(feature = "neural-cuda")
    }

    pub fn encode_single(
        &self,
        obs: &[f32; OBS_INPUT_DIM],
    ) -> Result<[f32; NEURAL_LATENT_DIM], String> {
        self.encode_single_slice(obs, 0)
    }

    pub fn encode_single_domain(
        &self,
        obs: &[f32; OBS_INPUT_DIM],
        domain_id: u8,
    ) -> Result<[f32; NEURAL_LATENT_DIM], String> {
        self.encode_single_slice(obs, domain_id)
    }

    pub fn encode_single_slice(
        &self,
        obs: &[f32],
        domain_id: u8,
    ) -> Result<[f32; NEURAL_LATENT_DIM], String> {
        if obs.len() != self.input_dim {
            return Err(format!(
                "encode_single_slice len {} != input_dim {}",
                obs.len(),
                self.input_dim
            ));
        }
        let x = Tensor::<2>::from_data(
            TensorData::new(obs.to_vec(), [1, self.input_dim]),
            &self.device,
        );
        let doh = self
            .has_film
            .then(|| domain_onehot_tensor(&[domain_id], &self.device));
        let z_vec = tensor_to_f32(
            self.model.encode_mod_ext(x, doh.as_ref(), self.film_norm),
            "burn z",
        )?;
        let mut out = [0.0f32; NEURAL_LATENT_DIM];
        out.copy_from_slice(&z_vec[..NEURAL_LATENT_DIM]);
        Ok(out)
    }

    pub fn predict_policy_domain(
        &self,
        z: &[f32; NEURAL_LATENT_DIM],
        domain_id: u8,
    ) -> Result<Option<Vec<f32>>, String> {
        if !self.has_policy {
            return Ok(None);
        }
        let z_t = Tensor::<2>::from_data(
            TensorData::new(z.to_vec(), [1, NEURAL_LATENT_DIM]),
            &self.device,
        );
        let logits = tensor_to_f32(self.model.predict_policy(z_t), "policy")?;
        let n = domain_action_count(domain_id).min(POLICY_ACTION_DIM);
        Ok(Some(logits[..n].to_vec()))
    }

    pub fn predict_batch(
        &self,
        z_batch: &[[f32; NEURAL_LATENT_DIM]],
        actions: &[usize],
    ) -> Result<Vec<NeuralStepOutput>, String> {
        self.predict_batch_domain(z_batch, actions, 0)
    }

    pub fn predict_batch_domain(
        &self,
        z_batch: &[[f32; NEURAL_LATENT_DIM]],
        actions: &[usize],
        domain_id: u8,
    ) -> Result<Vec<NeuralStepOutput>, String> {
        let b = z_batch.len();
        if b == 0 {
            return Ok(Vec::new());
        }
        let mut z_flat = Vec::with_capacity(b * NEURAL_LATENT_DIM);
        for z in z_batch {
            z_flat.extend_from_slice(z);
        }
        let mut a_flat = vec![0.0f32; b * ACTION_DIM];
        for (row, &act) in actions.iter().enumerate().take(b) {
            let av = crate::action_codec::encode_action_vec(domain_id, act);
            a_flat[row * ACTION_DIM..(row + 1) * ACTION_DIM].copy_from_slice(&av);
        }
        let z_t = Tensor::<2>::from_data(
            TensorData::new(z_flat, [b, NEURAL_LATENT_DIM]),
            &self.device,
        );
        let a_t = Tensor::<2>::from_data(TensorData::new(a_flat, [b, ACTION_DIM]), &self.device);
        let doh = self
            .has_film
            .then(|| domain_onehot_tensor(&vec![domain_id; b], &self.device));
        let (zn_t, rf_t, rf_act_opt) =
            self.model
                .predict_mod_ext(z_t, a_t, doh.as_ref(), self.film_norm, self.has_rf_action);
        let den_sl = if self.has_denoiser {
            Some(tensor_to_f32(
                self.model.predict_noise(zn_t.clone()),
                "denoiser",
            )?)
        } else {
            None
        };
        let val_sl = if self.has_value {
            Some(tensor_to_f32(
                self.model.predict_value(zn_t.clone()),
                "value",
            )?)
        } else {
            None
        };
        let rf_act_sl = match rf_act_opt {
            Some(t) => Some(tensor_to_f32(t, "rf_act")?),
            None => None,
        };
        let zn_sl = tensor_to_f32(zn_t, "z_next")?;
        let rf_sl = tensor_to_f32(rf_t, "rf")?;
        let mut out = Vec::with_capacity(b);
        for i in 0..b {
            let mut z_next = [0.0f32; NEURAL_LATENT_DIM];
            z_next.copy_from_slice(&zn_sl[i * NEURAL_LATENT_DIM..(i + 1) * NEURAL_LATENT_DIM]);
            let (reward, feas_logit, prog) = if let Some(ref ra) = rf_act_sl {
                (ra[i * 3], ra[i * 3 + 1], sig_f32(ra[i * 3 + 2]))
            } else {
                let pm: f32 = z_next[PROGRESS_SLICE_START..NEURAL_LATENT_DIM]
                    .iter()
                    .sum::<f32>()
                    / (NEURAL_LATENT_DIM - PROGRESS_SLICE_START) as f32;
                (rf_sl[i * 2], rf_sl[i * 2 + 1], sig_f32(pm))
            };
            out.push(NeuralStepOutput {
                z_next,
                reward,
                feasibility_prob: sig_f32(feas_logit / self.feas_temp),
                progress_readout: prog,
                denoiser_penalty: den_sl.as_ref().map_or(0.0, |d| d[i].max(0.0)),
                value: val_sl.as_ref().map_or(0.0, |v| v[i]),
            });
        }
        Ok(out)
    }

    /// Runs an entire `H`-step CEM rollout on-device without per-step GPU->CPU syncs.
    pub fn rollout_cem_gpu(
        &self,
        z_curr: &[f32; NEURAL_LATENT_DIM],
        seqs: &[Vec<usize>],
        domain_id: u8,
        norm_cap: f32,
    ) -> Result<GpuRolloutSummary, String> {
        let b = seqs.len();
        let h = seqs.first().map_or(0, Vec::len);
        if b == 0 || h == 0 {
            return Ok(GpuRolloutSummary {
                z_end: Vec::new(),
                rew_sums: Vec::new(),
                step_rew_sums: Vec::new(),
                phi_end: Vec::new(),
                min_feas: Vec::new(),
                log_feas_sums: Vec::new(),
                value_end: Vec::new(),
                den_sums: Vec::new(),
                ood_flags: Vec::new(),
            });
        }
        let mut z_flat = Vec::with_capacity(b * NEURAL_LATENT_DIM);
        for _ in 0..b {
            z_flat.extend_from_slice(z_curr);
        }
        let mut z_t = Tensor::<2>::from_data(
            TensorData::new(z_flat, [b, NEURAL_LATENT_DIM]),
            &self.device,
        );
        let doh = self
            .has_film
            .then(|| domain_onehot_tensor(&vec![domain_id; b], &self.device));
        let inv_temp = 1.0 / self.feas_temp;
        let norm_cap_sq = norm_cap * norm_cap;

        let mut rew_acc = Tensor::<2>::zeros([b, 1], &self.device);
        let mut srew_acc = Tensor::<2>::zeros([b, 1], &self.device);
        let mut log_f_acc = Tensor::<2>::zeros([b, 1], &self.device);
        let mut min_f = Tensor::<2>::ones([b, 1], &self.device);
        let mut den_acc = Tensor::<2>::zeros([b, 1], &self.device);
        let mut max_nsq = Tensor::<2>::zeros([b, 1], &self.device);
        let mut phi_last = Tensor::<2>::zeros([b, 1], &self.device);

        for t in 0..h {
            let mut a_flat = vec![0.0f32; b * ACTION_DIM];
            for (row, seq) in seqs.iter().enumerate() {
                let av = crate::action_codec::encode_action_vec(domain_id, seq[t]);
                a_flat[row * ACTION_DIM..(row + 1) * ACTION_DIM].copy_from_slice(&av);
            }
            let a_t =
                Tensor::<2>::from_data(TensorData::new(a_flat, [b, ACTION_DIM]), &self.device);
            let (zn, rf, rf_act) = self.model.predict_mod_ext(
                z_t,
                a_t,
                doh.as_ref(),
                self.film_norm,
                self.has_rf_action,
            );
            let (r_t, f_logit, p_t) = if let Some(ra) = rf_act {
                (
                    ra.clone().slice([0..b, 0..1]),
                    ra.clone().slice([0..b, 1..2]),
                    sigmoid(ra.slice([0..b, 2..3]).clamp(-30.0, 30.0)),
                )
            } else {
                (
                    rf.clone().slice([0..b, 0..1]),
                    rf.slice([0..b, 1..2]),
                    NeuralJepaModel::progression_readout(&zn),
                )
            };
            let f_prob = sigmoid((f_logit * inv_temp).clamp(-30.0, 30.0));
            rew_acc = rew_acc + r_t.clone() + p_t.clone() * 0.2;
            srew_acc = srew_acc + r_t;
            phi_last = p_t;
            min_f = min_f.min_pair(f_prob.clone());
            log_f_acc = log_f_acc + f_prob.clamp_min(1e-3).log();
            if self.has_denoiser {
                den_acc = den_acc + self.model.predict_noise(zn.clone()).clamp_min(0.0);
            }
            let nsq = zn.clone().powf_scalar(2.0).sum_dim(1);
            max_nsq = max_nsq.max_pair(nsq);
            z_t = zn;
        }
        let val_end = if self.has_value {
            tensor_to_f32(self.model.predict_value(z_t.clone()), "val_end")?
        } else {
            vec![0.0; b]
        };
        let zn_sl = tensor_to_f32(z_t, "z_end")?;
        let mut z_end = Vec::with_capacity(b);
        for chunk in zn_sl.as_chunks::<NEURAL_LATENT_DIM>().0 {
            z_end.push(*chunk);
        }
        let nsq_sl = tensor_to_f32(max_nsq, "max_nsq")?;
        Ok(GpuRolloutSummary {
            z_end,
            rew_sums: tensor_to_f32(rew_acc, "rew_sums")?,
            step_rew_sums: tensor_to_f32(srew_acc, "srew_sums")?,
            phi_end: tensor_to_f32(phi_last, "phi_end")?,
            min_feas: tensor_to_f32(min_f, "min_feas")?,
            log_feas_sums: tensor_to_f32(log_f_acc, "log_f")?,
            value_end: val_end,
            den_sums: tensor_to_f32(den_acc, "den_sums")?,
            ood_flags: nsq_sl.into_iter().map(|v| v > norm_cap_sq).collect(),
        })
    }
}

pub fn encode_single_burn(
    ckpt: &JepaCheckpoint,
    obs: &[f32; OBS_INPUT_DIM],
    use_cuda: bool,
) -> Result<[f32; NEURAL_LATENT_DIM], String> {
    NeuralBurnRuntime::from_checkpoint(ckpt, use_cuda)?.encode_single(obs)
}
