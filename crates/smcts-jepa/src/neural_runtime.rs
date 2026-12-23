use crate::checkpoint::{
    ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralStepOutput, OBS_INPUT_DIM,
    PROGRESS_SLICE_START,
};
use crate::neural_burn::{NeuralJepaModel, domain_onehot_tensor, select_device};
use crate::neural_codec::tensor_to_f32;
use burn::prelude::*;
use burn::tensor::TensorData;

pub struct NeuralBurnRuntime {
    model: NeuralJepaModel,
    device: Device,
    use_cuda: bool,
    has_denoiser: bool,
    has_film: bool,
    feas_temp: f32,
}

impl NeuralBurnRuntime {
    pub fn from_checkpoint(ckpt: &JepaCheckpoint, use_cuda: bool) -> Result<Self, String> {
        let device = select_device(use_cuda, false);
        let model = NeuralJepaModel::from_checkpoint(ckpt, &device)?;
        Ok(Self {
            model,
            device,
            use_cuda,
            has_denoiser: ckpt.denoiser_head.is_some(),
            has_film: ckpt.film_params.is_some(),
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
        self.encode_single_domain(obs, 0)
    }

    pub fn encode_single_domain(
        &self,
        obs: &[f32; OBS_INPUT_DIM],
        domain_id: u8,
    ) -> Result<[f32; NEURAL_LATENT_DIM], String> {
        let x = Tensor::<2>::from_data(
            TensorData::new(obs.to_vec(), [1, OBS_INPUT_DIM]),
            &self.device,
        );
        let doh = self
            .has_film
            .then(|| domain_onehot_tensor(&[domain_id], &self.device));
        let z_vec = tensor_to_f32(self.model.encode_mod(x, doh.as_ref()), "burn z")?;
        let mut out = [0.0f32; NEURAL_LATENT_DIM];
        out.copy_from_slice(&z_vec[..NEURAL_LATENT_DIM]);
        Ok(out)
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
        let (zn_t, rf_t) = self.model.predict_mod(z_t, a_t, doh.as_ref());
        let den_sl = if self.has_denoiser {
            Some(tensor_to_f32(
                self.model.predict_noise(zn_t.clone()),
                "denoiser",
            )?)
        } else {
            None
        };
        let zn_sl = tensor_to_f32(zn_t, "z_next")?;
        let rf_sl = tensor_to_f32(rf_t, "rf")?;
        let mut out = Vec::with_capacity(b);
        for i in 0..b {
            let mut z_next = [0.0f32; NEURAL_LATENT_DIM];
            z_next.copy_from_slice(&zn_sl[i * NEURAL_LATENT_DIM..(i + 1) * NEURAL_LATENT_DIM]);
            let prog_mean = z_next[PROGRESS_SLICE_START..NEURAL_LATENT_DIM]
                .iter()
                .copied()
                .sum::<f32>()
                / (NEURAL_LATENT_DIM - PROGRESS_SLICE_START) as f32;
            out.push(NeuralStepOutput {
                z_next,
                reward: rf_sl[i * 2],
                feasibility_prob: 1.0
                    / (1.0 + (-(rf_sl[i * 2 + 1] / self.feas_temp).clamp(-30.0, 30.0)).exp()),
                progress_readout: 1.0 / (1.0 + (-prog_mean.clamp(-30.0, 30.0)).exp()),
                denoiser_penalty: den_sl.as_ref().map_or(0.0, |d| d[i].max(0.0)),
            });
        }
        Ok(out)
    }
}

pub fn encode_single_burn(
    ckpt: &JepaCheckpoint,
    obs: &[f32; OBS_INPUT_DIM],
    use_cuda: bool,
) -> Result<[f32; NEURAL_LATENT_DIM], String> {
    NeuralBurnRuntime::from_checkpoint(ckpt, use_cuda)?.encode_single(obs)
}
