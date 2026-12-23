use crate::checkpoint::{
    JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, PROGRESS_SLICE_START, SigRegNormStats,
};
use crate::core_mode::NUM_DOMAINS;
use crate::embed::LatentVec;
use crate::ext_weights::{
    POLICY_ACTION_DIM, POLICY_HIDDEN_DIM, RF_ACTION_INPUT_DIM, VALUE_HIDDEN_DIM,
};
use crate::neural_burn_ext::{
    ExtExportFlags, apply_film_legacy_burn, apply_film_norm_burn, forward_policy_burn,
    forward_value_burn,
};
use crate::neural_codec::{init_linear_seeded, init_norm_ones};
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
    pub pred_film_gb: Linear,
    pub pred_film_gate: Linear,
    pub pred_film_val: Linear,
    pub head_rf_action: Linear,
    pub val1: Linear,
    pub val2: Linear,
    pub pol1: Linear,
    pub pol2: Linear,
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
        let (h, d) = (arch.hidden_dim, arch.latent_dim);
        let ln_cfg = || LayerNormConfig::new(h).with_epsilon(1e-5);
        let mut st = splitmix64(seed ^ 0x5162_E6A1_1177_0001);
        let mut m = Self {
            enc1: LinearConfig::new(arch.input_dim, h).init(device),
            ln1: ln_cfg().init(device),
            enc2: LinearConfig::new(h, h).init(device),
            ln2: ln_cfg().init(device),
            enc_out: LinearConfig::new(h, d).init(device),
            pred1: LinearConfig::new(d + arch.action_dim, h).init(device),
            pln1: ln_cfg().init(device),
            pred2: LinearConfig::new(h, h).init(device),
            pln2: ln_cfg().init(device),
            pred_out: LinearConfig::new(h, d).init(device),
            head_rf: LinearConfig::new(d, 2).init(device),
            denoiser_head: LinearConfig::new(d, 1).init(device),
            film_gb: LinearConfig::new(NUM_DOMAINS, d * 2).init(device),
            film_gate: LinearConfig::new(d, d).init(device),
            film_val: LinearConfig::new(d, d).init(device),
            pred_film_gb: LinearConfig::new(NUM_DOMAINS, d * 2).init(device),
            pred_film_gate: LinearConfig::new(d, d).init(device),
            pred_film_val: LinearConfig::new(d, d).init(device),
            head_rf_action: LinearConfig::new(RF_ACTION_INPUT_DIM, 3).init(device),
            val1: LinearConfig::new(d, VALUE_HIDDEN_DIM).init(device),
            val2: LinearConfig::new(VALUE_HIDDEN_DIM, 1).init(device),
            pol1: LinearConfig::new(d, POLICY_HIDDEN_DIM).init(device),
            pol2: LinearConfig::new(POLICY_HIDDEN_DIM, POLICY_ACTION_DIM).init(device),
        };
        init_linear_seeded(&mut m.enc1, arch.input_dim, h, device, &mut st);
        init_norm_ones(&mut m.ln1, h, device);
        init_linear_seeded(&mut m.enc2, h, h, device, &mut st);
        init_norm_ones(&mut m.ln2, h, device);
        init_linear_seeded(&mut m.enc_out, h, d, device, &mut st);
        init_linear_seeded(&mut m.pred1, d + arch.action_dim, h, device, &mut st);
        init_norm_ones(&mut m.pln1, h, device);
        init_linear_seeded(&mut m.pred2, h, h, device, &mut st);
        init_norm_ones(&mut m.pln2, h, device);
        init_linear_seeded(&mut m.pred_out, h, d, device, &mut st);
        init_linear_seeded(&mut m.head_rf, d, 2, device, &mut st);
        init_linear_seeded(&mut m.denoiser_head, d, 1, device, &mut st);
        init_linear_seeded(&mut m.film_gb, NUM_DOMAINS, d * 2, device, &mut st);
        init_linear_seeded(&mut m.film_gate, d, d, device, &mut st);
        init_linear_seeded(&mut m.film_val, d, d, device, &mut st);
        init_linear_seeded(&mut m.pred_film_gb, NUM_DOMAINS, d * 2, device, &mut st);
        init_linear_seeded(&mut m.pred_film_gate, d, d, device, &mut st);
        init_linear_seeded(&mut m.pred_film_val, d, d, device, &mut st);
        init_linear_seeded(
            &mut m.head_rf_action,
            RF_ACTION_INPUT_DIM,
            3,
            device,
            &mut st,
        );
        init_linear_seeded(&mut m.val1, d, VALUE_HIDDEN_DIM, device, &mut st);
        init_linear_seeded(&mut m.val2, VALUE_HIDDEN_DIM, 1, device, &mut st);
        init_linear_seeded(&mut m.pol1, d, POLICY_HIDDEN_DIM, device, &mut st);
        init_linear_seeded(
            &mut m.pol2,
            POLICY_HIDDEN_DIM,
            POLICY_ACTION_DIM,
            device,
            &mut st,
        );
        m
    }

    #[must_use]
    pub fn encode(&self, obs: Tensor<2>) -> Tensor<2> {
        let h1 = gelu(self.ln1.forward(self.enc1.forward(obs)));
        let h2 = gelu(self.ln2.forward(self.enc2.forward(h1.clone()))) + h1;
        self.enc_out.forward(h2)
    }

    #[must_use]
    pub fn encode_mod(&self, obs: Tensor<2>, domain_oh: Option<&Tensor<2>>) -> Tensor<2> {
        self.encode_mod_ext(obs, domain_oh, false)
    }

    #[must_use]
    pub fn encode_mod_ext(
        &self,
        obs: Tensor<2>,
        domain_oh: Option<&Tensor<2>>,
        film_norm: bool,
    ) -> Tensor<2> {
        let z = self.encode(obs);
        match domain_oh {
            Some(doh) if film_norm => {
                apply_film_norm_burn(z, doh, &self.film_gb, &self.film_gate, &self.film_val)
            }
            Some(doh) => {
                apply_film_legacy_burn(z, doh, &self.film_gb, &self.film_gate, &self.film_val)
            }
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
        let (z_next, rf, _) = self.predict_mod_ext(z, action_onehot, domain_oh, false, false);
        (z_next, rf)
    }

    #[must_use]
    pub fn predict_mod_ext(
        &self,
        z: Tensor<2>,
        action_onehot: Tensor<2>,
        domain_oh: Option<&Tensor<2>>,
        film_norm: bool,
        use_rf_action: bool,
    ) -> (Tensor<2>, Tensor<2>, Option<Tensor<2>>) {
        let inp = Tensor::cat(vec![z.clone(), action_onehot.clone()], 1);
        let h1 = gelu(self.pln1.forward(self.pred1.forward(inp)));
        let h2 = gelu(self.pln2.forward(self.pred2.forward(h1.clone()))) + h1;
        let mut dz = self.pred_out.forward(h2);
        if let Some(doh) = domain_oh {
            dz = if film_norm {
                apply_film_norm_burn(
                    dz,
                    doh,
                    &self.pred_film_gb,
                    &self.pred_film_gate,
                    &self.pred_film_val,
                )
            } else {
                apply_film_legacy_burn(dz, doh, &self.film_gb, &self.film_gate, &self.film_val)
            };
        }
        let z_next = z.clone() + dz;
        let rf = self.head_rf.forward(z_next.clone());
        let rf_act = use_rf_action.then(|| {
            let cat = Tensor::cat(vec![z, action_onehot, z_next.clone()], 1);
            self.head_rf_action.forward(cat)
        });
        (z_next, rf, rf_act)
    }

    #[must_use]
    pub fn predict_noise(&self, z_next: Tensor<2>) -> Tensor<2> {
        self.denoiser_head.forward(z_next)
    }

    #[must_use]
    pub fn predict_value(&self, z: Tensor<2>) -> Tensor<2> {
        forward_value_burn(self, z)
    }

    #[must_use]
    pub fn predict_policy(&self, z: Tensor<2>) -> Tensor<2> {
        forward_policy_burn(self, z)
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
        let flags = ExtExportFlags::legacy(export_film);
        self.to_checkpoint_ext(
            arch,
            proj_w,
            proj_lo,
            proj_hi,
            d_cal_quantile,
            d_cal_linf_quantile,
            d_cal_residuals_count,
            sigreg_stats,
            export_denoiser,
            &flags,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn to_checkpoint_ext(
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
        flags: &ExtExportFlags,
    ) -> Result<JepaCheckpoint, String> {
        crate::neural_burn_io::export_checkpoint_ext(
            self,
            arch,
            proj_w,
            proj_lo,
            proj_hi,
            d_cal_quantile,
            d_cal_linf_quantile,
            d_cal_residuals_count,
            sigreg_stats,
            export_denoiser,
            flags,
        )
    }

    pub fn from_checkpoint(ckpt: &JepaCheckpoint, device: &Device) -> Result<Self, String> {
        crate::neural_burn_io::load_model_from_checkpoint(ckpt, device)
    }
}
