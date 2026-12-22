use crate::checkpoint::{
    ACTION_DIM, DenseWeights, JepaCheckpoint, NEURAL_CKPT_SCHEMA, NEURAL_LATENT_DIM,
    NeuralArchConfig, NeuralStepOutput, NormWeights, OBS_INPUT_DIM, PROGRESS_SLICE_START,
    SigRegNormStats,
};
use crate::embed::LatentVec;
use crate::world_model::splitmix64;
use burn::module::{Module, Param};
use burn::nn::{LayerNorm, LayerNormConfig, Linear, LinearConfig};
use burn::prelude::*;
use burn::tensor::TensorData;
use burn::tensor::activation::{gelu, sigmoid};

#[derive(Module, Debug)]
pub struct NeuralJepaModel {
    pub enc1: Linear,
    pub ln1: LayerNorm,
    pub enc2: Linear,
    pub ln2: LayerNorm,
    pub enc_out: Linear,
    pub pred1: Linear,
    pub pln1: LayerNorm,
    pub pred2: Linear,
    pub pln2: LayerNorm,
    pub pred_out: Linear,
    pub head_rf: Linear,
}

#[must_use]
pub fn select_device(use_cuda: bool, autodiff: bool) -> Device {
    #[cfg(feature = "neural-cuda")]
    let base = if use_cuda {
        Device::cuda(0)
    } else {
        Device::flex()
    };
    #[cfg(not(feature = "neural-cuda"))]
    let base = {
        let _ = use_cuda;
        Device::flex()
    };
    if autodiff { base.autodiff() } else { base }
}

impl NeuralJepaModel {
    #[must_use]
    pub fn init(arch: NeuralArchConfig, device: &Device) -> Self {
        let h = arch.hidden_dim;
        let ln_cfg = || LayerNormConfig::new(h).with_epsilon(1e-5);
        Self {
            enc1: LinearConfig::new(arch.input_dim, h).init(device),
            ln1: ln_cfg().init(device),
            enc2: LinearConfig::new(h, h).init(device),
            ln2: ln_cfg().init(device),
            enc_out: LinearConfig::new(h, arch.latent_dim).init(device),
            pred1: LinearConfig::new(arch.latent_dim + arch.action_dim, h).init(device),
            pln1: ln_cfg().init(device),
            pred2: LinearConfig::new(h, h).init(device),
            pln2: ln_cfg().init(device),
            pred_out: LinearConfig::new(h, arch.latent_dim).init(device),
            head_rf: LinearConfig::new(arch.latent_dim, 2).init(device),
        }
    }

    #[must_use]
    pub fn encode(&self, obs: Tensor<2>) -> Tensor<2> {
        let h1 = gelu(self.ln1.forward(self.enc1.forward(obs)));
        let h2 = gelu(self.ln2.forward(self.enc2.forward(h1.clone()))) + h1;
        self.enc_out.forward(h2)
    }

    #[must_use]
    pub fn predict(&self, z: Tensor<2>, action_onehot: Tensor<2>) -> (Tensor<2>, Tensor<2>) {
        let inp = Tensor::cat(vec![z.clone(), action_onehot], 1);
        let h1 = gelu(self.pln1.forward(self.pred1.forward(inp)));
        let h2 = gelu(self.pln2.forward(self.pred2.forward(h1.clone()))) + h1;
        let z_next = z + self.pred_out.forward(h2);
        let rf = self.head_rf.forward(z_next.clone());
        (z_next, rf)
    }

    #[must_use]
    pub fn progression_readout(z: &Tensor<2>) -> Tensor<2> {
        let [b, _] = z.dims();
        let slice = z
            .clone()
            .slice([0..b, PROGRESS_SLICE_START..NEURAL_LATENT_DIM]);
        sigmoid(slice.mean_dim(1))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn to_checkpoint(
        &self,
        arch: NeuralArchConfig,
        proj_w: Vec<f32>,
        proj_lo: LatentVec,
        proj_hi: LatentVec,
        d_cal_quantile: f32,
        d_cal_residuals_count: usize,
        sigreg_stats: SigRegNormStats,
    ) -> Result<JepaCheckpoint, String> {
        Ok(JepaCheckpoint {
            schema: NEURAL_CKPT_SCHEMA.to_string(),
            arch,
            enc1: export_linear(&self.enc1, arch.input_dim, arch.hidden_dim)?,
            ln1: export_norm(&self.ln1)?,
            enc2: export_linear(&self.enc2, arch.hidden_dim, arch.hidden_dim)?,
            ln2: export_norm(&self.ln2)?,
            enc_out: export_linear(&self.enc_out, arch.hidden_dim, arch.latent_dim)?,
            pred1: export_linear(
                &self.pred1,
                arch.latent_dim + arch.action_dim,
                arch.hidden_dim,
            )?,
            pln1: export_norm(&self.pln1)?,
            pred2: export_linear(&self.pred2, arch.hidden_dim, arch.hidden_dim)?,
            pln2: export_norm(&self.pln2)?,
            pred_out: export_linear(&self.pred_out, arch.hidden_dim, arch.latent_dim)?,
            head_rf: export_linear(&self.head_rf, arch.latent_dim, 2)?,
            proj_w,
            proj_lo,
            proj_hi,
            d_cal_quantile,
            d_cal_residuals_count,
            sigreg_stats,
        })
    }

    pub fn from_checkpoint(ckpt: &JepaCheckpoint, device: &Device) -> Result<Self, String> {
        ckpt.validate()?;
        let mut m = Self::init(ckpt.arch, device);
        load_linear(&mut m.enc1, &ckpt.enc1, device);
        load_norm(&mut m.ln1, &ckpt.ln1, device);
        load_linear(&mut m.enc2, &ckpt.enc2, device);
        load_norm(&mut m.ln2, &ckpt.ln2, device);
        load_linear(&mut m.enc_out, &ckpt.enc_out, device);
        load_linear(&mut m.pred1, &ckpt.pred1, device);
        load_norm(&mut m.pln1, &ckpt.pln1, device);
        load_linear(&mut m.pred2, &ckpt.pred2, device);
        load_norm(&mut m.pln2, &ckpt.pln2, device);
        load_linear(&mut m.pred_out, &ckpt.pred_out, device);
        load_linear(&mut m.head_rf, &ckpt.head_rf, device);
        Ok(m)
    }
}

fn tensor_to_f32<const D: usize>(t: Tensor<D>, tag: &str) -> Result<Vec<f32>, String> {
    let data = t.detach().to_data();
    Ok(data
        .as_slice::<f32>()
        .map_err(|e| format!("export {tag}: {e:?}"))?
        .to_vec())
}

fn export_linear(lin: &Linear, rows: usize, cols: usize) -> Result<DenseWeights, String> {
    let weight = tensor_to_f32(lin.weight.val(), "weight")?;
    let bias = match &lin.bias {
        Some(b) => tensor_to_f32(b.val(), "bias")?,
        None => vec![0.0; cols],
    };
    Ok(DenseWeights {
        rows,
        cols,
        weight,
        bias,
    })
}

fn export_norm(ln: &LayerNorm) -> Result<NormWeights, String> {
    let gamma = tensor_to_f32(ln.gamma.val(), "gamma")?;
    let beta = match &ln.beta {
        Some(b) => tensor_to_f32(b.val(), "beta")?,
        None => vec![0.0; gamma.len()],
    };
    Ok(NormWeights { gamma, beta })
}

fn load_linear(dst: &mut Linear, src: &DenseWeights, device: &Device) {
    dst.weight = Param::from_tensor(Tensor::<2>::from_data(
        TensorData::new(src.weight.clone(), [src.rows, src.cols]),
        device,
    ));
    dst.bias = Some(Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(src.bias.clone(), [src.cols]),
        device,
    )));
}

fn load_norm(dst: &mut LayerNorm, src: &NormWeights, device: &Device) {
    dst.gamma = Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(src.gamma.clone(), [src.gamma.len()]),
        device,
    ));
    dst.beta = Some(Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(src.beta.clone(), [src.beta.len()]),
        device,
    )));
}

#[must_use]
pub fn random_unit_directions(num_dirs: usize, seed: u64, device: &Device) -> Tensor<2> {
    let mut vals = vec![0.0f32; NEURAL_LATENT_DIM * num_dirs];
    let mut h = splitmix64(seed ^ 0xA11C_E516_2E60_0001);
    for col in 0..num_dirs {
        let mut col_vec = [0.0f32; NEURAL_LATENT_DIM];
        let mut norm2 = 0.0f32;
        for slot in &mut col_vec {
            h = splitmix64(h);
            let u1 = (((h >> 40) as f32) + 1.0) / 16_777_217.0;
            h = splitmix64(h);
            let u2 = ((h >> 40) as f32) / 16_777_216.0;
            let g = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos();
            *slot = g;
            norm2 += g * g;
        }
        let inv = 1.0 / norm2.sqrt().max(1e-6);
        for (row, &cv) in col_vec.iter().enumerate() {
            vals[row * num_dirs + col] = cv * inv;
        }
    }
    Tensor::<2>::from_data(TensorData::new(vals, [NEURAL_LATENT_DIM, num_dirs]), device)
}

/// Differentiable Epps-Pulley 1D random-projection SIGReg regularizer toward N(0, I_64).
#[must_use]
pub fn sigreg_epps_pulley_loss(z: Tensor<2>, dirs: &Tensor<2>) -> Tensor<1> {
    let proj = z.matmul(dirs.clone()); // [B, M]
    let t_grid = [0.25f32, 0.5, 1.0, 1.5, 2.0, 2.5];
    let mut acc: Option<Tensor<1>> = None;
    for &t in &t_grid {
        let ang = proj.clone() * t;
        let mean_cos = ang.clone().cos().mean_dim(0); // [1, M]
        let mean_sin = ang.sin().mean_dim(0); // [1, M]
        let target_cf = (-0.5 * t * t).exp();
        let weight = target_cf;
        let term =
            ((mean_cos - target_cf).powf_scalar(2.0) + mean_sin.powf_scalar(2.0)).mean() * weight;
        acc = Some(match acc {
            Some(prev) => prev + term,
            None => term,
        });
    }
    acc.expect("non-empty t_grid") / (t_grid.len() as f32)
}

pub struct NeuralBurnRuntime {
    model: NeuralJepaModel,
    device: Device,
    use_cuda: bool,
}

impl NeuralBurnRuntime {
    pub fn from_checkpoint(ckpt: &JepaCheckpoint, use_cuda: bool) -> Result<Self, String> {
        let device = select_device(use_cuda, false);
        let model = NeuralJepaModel::from_checkpoint(ckpt, &device)?;
        Ok(Self {
            model,
            device,
            use_cuda,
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
        let x = Tensor::<2>::from_data(
            TensorData::new(obs.to_vec(), [1, OBS_INPUT_DIM]),
            &self.device,
        );
        let z_vec = tensor_to_f32(self.model.encode(x), "burn z")?;
        let mut out = [0.0f32; NEURAL_LATENT_DIM];
        out.copy_from_slice(&z_vec[..NEURAL_LATENT_DIM]);
        Ok(out)
    }

    pub fn predict_batch(
        &self,
        z_batch: &[[f32; NEURAL_LATENT_DIM]],
        actions: &[usize],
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
            a_flat[row * ACTION_DIM + (act % ACTION_DIM)] = 1.0;
        }
        let z_t = Tensor::<2>::from_data(
            TensorData::new(z_flat, [b, NEURAL_LATENT_DIM]),
            &self.device,
        );
        let a_t = Tensor::<2>::from_data(TensorData::new(a_flat, [b, ACTION_DIM]), &self.device);
        let (zn_t, rf_t) = self.model.predict(z_t, a_t);
        let zn_sl = tensor_to_f32(zn_t, "z_next")?;
        let rf_sl = tensor_to_f32(rf_t, "rf")?;

        let mut out = Vec::with_capacity(b);
        for i in 0..b {
            let mut z_next = [0.0f32; NEURAL_LATENT_DIM];
            z_next.copy_from_slice(&zn_sl[i * NEURAL_LATENT_DIM..(i + 1) * NEURAL_LATENT_DIM]);
            let reward = rf_sl[i * 2];
            let feasibility_prob = 1.0 / (1.0 + (-rf_sl[i * 2 + 1].clamp(-30.0, 30.0)).exp());
            let prog_mean = z_next[PROGRESS_SLICE_START..NEURAL_LATENT_DIM]
                .iter()
                .copied()
                .sum::<f32>()
                / (NEURAL_LATENT_DIM - PROGRESS_SLICE_START) as f32;
            out.push(NeuralStepOutput {
                z_next,
                reward,
                feasibility_prob,
                progress_readout: 1.0 / (1.0 + (-prog_mean.clamp(-30.0, 30.0)).exp()),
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
