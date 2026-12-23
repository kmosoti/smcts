use crate::checkpoint::{
    JepaCheckpoint, NEURAL_CKPT_SCHEMA, NEURAL_LATENT_DIM, NeuralArchConfig, PROGRESS_SLICE_START,
    SigRegNormStats,
};
use crate::core_mode::{CoreModulationWeights, NUM_DOMAINS};
use crate::embed::LatentVec;
use crate::neural_codec::{
    export_linear, export_norm, init_linear_seeded, init_norm_ones, load_linear, load_norm,
};
pub use crate::neural_loss::{
    per_domain_manifold_loss, radial_chi_sq_tail_loss, random_unit_directions,
    sigreg_epps_pulley_loss,
};
pub use crate::neural_runtime::{NeuralBurnRuntime, encode_single_burn};
use crate::world_model::splitmix64;
use burn::module::Module;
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
    pub denoiser_head: Linear,
    pub film_gb: Linear,
    pub film_gate: Linear,
    pub film_val: Linear,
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

pub fn domain_onehot_tensor(domains: &[u8], device: &Device) -> Tensor<2> {
    let b = domains.len();
    let mut flat = vec![0.0f32; b * NUM_DOMAINS];
    for (row, &d) in domains.iter().enumerate() {
        flat[row * NUM_DOMAINS + (usize::from(d) % NUM_DOMAINS)] = 1.0;
    }
    Tensor::<2>::from_data(TensorData::new(flat, [b, NUM_DOMAINS]), device)
}

impl NeuralJepaModel {
    #[must_use]
    pub fn init(arch: NeuralArchConfig, device: &Device) -> Self {
        Self::init_seeded(arch, device, 2026)
    }

    #[must_use]
    pub fn init_seeded(arch: NeuralArchConfig, device: &Device, seed: u64) -> Self {
        let h = arch.hidden_dim;
        let ln_cfg = || LayerNormConfig::new(h).with_epsilon(1e-5);
        let mut st = splitmix64(seed ^ 0x5162_E6A1_1177_0001);
        let mut m = Self {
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
            denoiser_head: LinearConfig::new(arch.latent_dim, 1).init(device),
            film_gb: LinearConfig::new(NUM_DOMAINS, arch.latent_dim * 2).init(device),
            film_gate: LinearConfig::new(arch.latent_dim, arch.latent_dim).init(device),
            film_val: LinearConfig::new(arch.latent_dim, arch.latent_dim).init(device),
        };
        init_linear_seeded(&mut m.enc1, arch.input_dim, h, device, &mut st);
        init_norm_ones(&mut m.ln1, h, device);
        init_linear_seeded(&mut m.enc2, h, h, device, &mut st);
        init_norm_ones(&mut m.ln2, h, device);
        init_linear_seeded(&mut m.enc_out, h, arch.latent_dim, device, &mut st);
        init_linear_seeded(
            &mut m.pred1,
            arch.latent_dim + arch.action_dim,
            h,
            device,
            &mut st,
        );
        init_norm_ones(&mut m.pln1, h, device);
        init_linear_seeded(&mut m.pred2, h, h, device, &mut st);
        init_norm_ones(&mut m.pln2, h, device);
        init_linear_seeded(&mut m.pred_out, h, arch.latent_dim, device, &mut st);
        init_linear_seeded(&mut m.head_rf, arch.latent_dim, 2, device, &mut st);
        init_linear_seeded(&mut m.denoiser_head, arch.latent_dim, 1, device, &mut st);
        init_linear_seeded(
            &mut m.film_gb,
            NUM_DOMAINS,
            arch.latent_dim * 2,
            device,
            &mut st,
        );
        init_linear_seeded(
            &mut m.film_gate,
            arch.latent_dim,
            arch.latent_dim,
            device,
            &mut st,
        );
        init_linear_seeded(
            &mut m.film_val,
            arch.latent_dim,
            arch.latent_dim,
            device,
            &mut st,
        );
        m
    }

    fn apply_film_swiglu(&self, z: Tensor<2>, domain_oh: &Tensor<2>) -> Tensor<2> {
        let [b, d] = z.dims();
        let gb = self.film_gb.forward(domain_oh.clone());
        let gamma = gb.clone().slice([0..b, 0..d]) + 1.0;
        let beta = gb.slice([0..b, d..(d * 2)]);
        let film = z * gamma + beta;
        let g = self.film_gate.forward(film.clone());
        let gate = g.clone() * sigmoid(g);
        let val = self.film_val.forward(film.clone());
        film + gate * val
    }

    #[must_use]
    pub fn encode(&self, obs: Tensor<2>) -> Tensor<2> {
        let h1 = gelu(self.ln1.forward(self.enc1.forward(obs)));
        let h2 = gelu(self.ln2.forward(self.enc2.forward(h1.clone()))) + h1;
        self.enc_out.forward(h2)
    }

    #[must_use]
    pub fn encode_mod(&self, obs: Tensor<2>, domain_oh: Option<&Tensor<2>>) -> Tensor<2> {
        let z = self.encode(obs);
        match domain_oh {
            Some(doh) => self.apply_film_swiglu(z, doh),
            None => z,
        }
    }

    #[must_use]
    pub fn predict(&self, z: Tensor<2>, action_onehot: Tensor<2>) -> (Tensor<2>, Tensor<2>) {
        self.predict_mod(z, action_onehot, None)
    }

    #[must_use]
    pub fn predict_mod(
        &self,
        z: Tensor<2>,
        action_onehot: Tensor<2>,
        domain_oh: Option<&Tensor<2>>,
    ) -> (Tensor<2>, Tensor<2>) {
        let inp = Tensor::cat(vec![z.clone(), action_onehot], 1);
        let h1 = gelu(self.pln1.forward(self.pred1.forward(inp)));
        let h2 = gelu(self.pln2.forward(self.pred2.forward(h1.clone()))) + h1;
        let mut dz = self.pred_out.forward(h2);
        if let Some(doh) = domain_oh {
            dz = self.apply_film_swiglu(dz, doh);
        }
        let z_next = z + dz;
        let rf = self.head_rf.forward(z_next.clone());
        (z_next, rf)
    }

    #[must_use]
    pub fn predict_noise(&self, z_next: Tensor<2>) -> Tensor<2> {
        self.denoiser_head.forward(z_next)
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
        d_cal_linf_quantile: f32,
        d_cal_residuals_count: usize,
        sigreg_stats: SigRegNormStats,
        export_denoiser: bool,
        export_film: bool,
    ) -> Result<JepaCheckpoint, String> {
        let denoiser_head = if export_denoiser {
            Some(export_linear(&self.denoiser_head, arch.latent_dim, 1)?)
        } else {
            None
        };
        let film_params = if export_film {
            let gb = export_linear(&self.film_gb, NUM_DOMAINS, arch.latent_dim * 2)?;
            let d = arch.latent_dim;
            let mut domain_gamma = vec![1.0f32; NUM_DOMAINS * d];
            let mut domain_beta = vec![0.0f32; NUM_DOMAINS * d];
            for dom in 0..NUM_DOMAINS {
                let w_row = &gb.weight[dom * (2 * d)..(dom + 1) * (2 * d)];
                for i in 0..d {
                    domain_gamma[dom * d + i] = w_row[i] + gb.bias[i] + 1.0;
                    domain_beta[dom * d + i] = w_row[d + i] + gb.bias[d + i];
                }
            }
            Some(CoreModulationWeights {
                latent_dim: d,
                domain_gamma,
                domain_beta,
                gate_w: export_linear(&self.film_gate, d, d)?,
                value_w: export_linear(&self.film_val, d, d)?,
            })
        } else {
            None
        };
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
            d_cal_linf_quantile,
            core_mode: if export_film { "modulated" } else { "isolated" }.to_string(),
            rollout_horizon: 1,
            input_noise_std: 0.0,
            denoiser_weight: 0.0,
            seed: 0,
            feas_temperature: 1.0,
            denoiser_head,
            film_params,
        })
    }

    pub fn from_checkpoint(ckpt: &JepaCheckpoint, device: &Device) -> Result<Self, String> {
        ckpt.validate()?;
        let mut m = Self::init_seeded(ckpt.arch, device, ckpt.seed);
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
        if let Some(ref dh) = ckpt.denoiser_head {
            load_linear(&mut m.denoiser_head, dh, device);
        }
        if let Some(ref fp) = ckpt.film_params {
            let d = fp.latent_dim;
            let mut weight = vec![0.0f32; NUM_DOMAINS * 2 * d];
            for dom in 0..NUM_DOMAINS {
                for i in 0..d {
                    weight[dom * (2 * d) + i] = fp.domain_gamma[dom * d + i] - 1.0;
                    weight[dom * (2 * d) + d + i] = fp.domain_beta[dom * d + i];
                }
            }
            let gb = crate::checkpoint::DenseWeights {
                rows: NUM_DOMAINS,
                cols: 2 * d,
                weight,
                bias: vec![0.0; 2 * d],
            };
            load_linear(&mut m.film_gb, &gb, device);
            load_linear(&mut m.film_gate, &fp.gate_w, device);
            load_linear(&mut m.film_val, &fp.value_w, device);
        }
        Ok(m)
    }
}
