use crate::checkpoint::{DenseWeights, NEURAL_LATENT_DIM, NeuralArchConfig};
use crate::core_mode::{CoreModulationWeights, NUM_DOMAINS};
use crate::ext_weights::{
    JepaExtWeights, MlpHeadWeights, POLICY_ACTION_DIM, POLICY_HIDDEN_DIM, RF_ACTION_INPUT_DIM,
    VALUE_HIDDEN_DIM,
};
use crate::neural_burn::NeuralJepaModel;
use crate::neural_codec::{export_linear, load_linear};
use burn::nn::{LayerNorm, Linear};
use burn::prelude::*;
use burn::tensor::activation::{gelu, sigmoid};

pub struct ExtExportFlags {
    pub export_film: bool,
    pub film_norm: bool,
    pub export_rf_action: bool,
    pub export_value: bool,
    pub export_policy: bool,
    pub mu_prior_crafter: [f32; NEURAL_LATENT_DIM],
    pub mu_prior_zendo: [f32; NEURAL_LATENT_DIM],
    pub has_domain_mu_prior: bool,
}

impl ExtExportFlags {
    #[must_use]
    pub const fn legacy(export_film: bool) -> Self {
        Self {
            export_film,
            film_norm: false,
            export_rf_action: false,
            export_value: false,
            export_policy: false,
            mu_prior_crafter: [0.0; NEURAL_LATENT_DIM],
            mu_prior_zendo: [0.0; NEURAL_LATENT_DIM],
            has_domain_mu_prior: false,
        }
    }
}

#[must_use]
pub fn apply_film_norm_burn(
    z: Tensor<2>,
    domain_oh: &Tensor<2>,
    film_gb: &Linear,
    film_gate: &Linear,
    film_val: &Linear,
) -> Tensor<2> {
    let [b, d] = z.dims();
    let ms = z.clone().powf_scalar(2.0).mean_dim(1).add_scalar(1e-5);
    let z_norm = z.clone() / ms.sqrt();
    let gb = film_gb.forward(domain_oh.clone());
    let gamma = (gb.clone().slice([0..b, 0..d]) + 1.0).clamp(0.25, 2.0);
    let beta = gb.slice([0..b, d..(d * 2)]).clamp(-2.0, 2.0);
    let film = z_norm * gamma + beta;
    let gate = sigmoid(film_gate.forward(film.clone()));
    let val = film_val.forward(film).clamp(-4.0, 4.0);
    z + gate * val
}

#[must_use]
pub fn apply_film_legacy_burn(
    z: Tensor<2>,
    domain_oh: &Tensor<2>,
    film_gb: &Linear,
    film_gate: &Linear,
    film_val: &Linear,
) -> Tensor<2> {
    let [b, d] = z.dims();
    let gb = film_gb.forward(domain_oh.clone());
    let gamma = gb.clone().slice([0..b, 0..d]) + 1.0;
    let beta = gb.slice([0..b, d..(d * 2)]);
    let film = z * gamma + beta;
    let g = film_gate.forward(film.clone());
    let gate = g.clone() * sigmoid(g);
    let val = film_val.forward(film.clone());
    film + gate * val
}

pub fn export_film_weights(
    film_gb: &Linear,
    film_gate: &Linear,
    film_val: &Linear,
    d: usize,
) -> Result<CoreModulationWeights, String> {
    let gb = export_linear(film_gb, NUM_DOMAINS, d * 2)?;
    let mut domain_gamma = vec![1.0f32; NUM_DOMAINS * d];
    let mut domain_beta = vec![0.0f32; NUM_DOMAINS * d];
    for dom in 0..NUM_DOMAINS {
        let w_row = &gb.weight[dom * (2 * d)..(dom + 1) * (2 * d)];
        for i in 0..d {
            domain_gamma[dom * d + i] = w_row[i] + gb.bias[i] + 1.0;
            domain_beta[dom * d + i] = w_row[d + i] + gb.bias[d + i];
        }
    }
    Ok(CoreModulationWeights {
        latent_dim: d,
        domain_gamma,
        domain_beta,
        gate_w: export_linear(film_gate, d, d)?,
        value_w: export_linear(film_val, d, d)?,
    })
}

pub fn load_film_weights(
    fp: &CoreModulationWeights,
    film_gb: &mut Linear,
    film_gate: &mut Linear,
    film_val: &mut Linear,
    device: &Device,
) {
    let d = fp.latent_dim;
    let mut weight = vec![0.0f32; NUM_DOMAINS * 2 * d];
    for dom in 0..NUM_DOMAINS {
        for i in 0..d {
            weight[dom * (2 * d) + i] = fp.domain_gamma[dom * d + i] - 1.0;
            weight[dom * (2 * d) + d + i] = fp.domain_beta[dom * d + i];
        }
    }
    let gb = DenseWeights {
        rows: NUM_DOMAINS,
        cols: 2 * d,
        weight,
        bias: vec![0.0; 2 * d],
    };
    load_linear(film_gb, &gb, device);
    load_linear(film_gate, &fp.gate_w, device);
    load_linear(film_val, &fp.value_w, device);
}

pub fn export_ext_weights(
    model: &NeuralJepaModel,
    arch: NeuralArchConfig,
    flags: &ExtExportFlags,
) -> Result<Option<JepaExtWeights>, String> {
    let any = flags.film_norm
        || flags.export_rf_action
        || flags.export_value
        || flags.export_policy
        || flags.has_domain_mu_prior;
    if !any {
        return Ok(None);
    }
    let pred_film = if flags.export_film && flags.film_norm {
        Some(export_film_weights(
            &model.pred_film_gb,
            &model.pred_film_gate,
            &model.pred_film_val,
            arch.latent_dim,
        )?)
    } else {
        None
    };
    let head_rf_action = if flags.export_rf_action {
        Some(export_linear(
            &model.head_rf_action,
            RF_ACTION_INPUT_DIM,
            3,
        )?)
    } else {
        None
    };
    let head_value = if flags.export_value {
        Some(MlpHeadWeights {
            w1: export_linear(&model.val1, arch.latent_dim, VALUE_HIDDEN_DIM)?,
            w2: export_linear(&model.val2, VALUE_HIDDEN_DIM, 1)?,
        })
    } else {
        None
    };
    let head_policy = if flags.export_policy {
        Some(MlpHeadWeights {
            w1: export_linear(&model.pol1, arch.latent_dim, POLICY_HIDDEN_DIM)?,
            w2: export_linear(&model.pol2, POLICY_HIDDEN_DIM, POLICY_ACTION_DIM)?,
        })
    } else {
        None
    };
    Ok(Some(JepaExtWeights {
        pred_film,
        film_norm: flags.film_norm,
        head_rf_action,
        head_value,
        head_policy,
        mu_prior_crafter: flags.mu_prior_crafter.to_vec(),
        mu_prior_zendo: flags.mu_prior_zendo.to_vec(),
        has_domain_mu_prior: flags.has_domain_mu_prior,
    }))
}

pub fn load_ext_weights(model: &mut NeuralJepaModel, ext: &JepaExtWeights, device: &Device) {
    if let Some(ref pf) = ext.pred_film {
        load_film_weights(
            pf,
            &mut model.pred_film_gb,
            &mut model.pred_film_gate,
            &mut model.pred_film_val,
            device,
        );
    }
    if let Some(ref hrf) = ext.head_rf_action {
        load_linear(&mut model.head_rf_action, hrf, device);
    }
    if let Some(ref hv) = ext.head_value {
        load_linear(&mut model.val1, &hv.w1, device);
        load_linear(&mut model.val2, &hv.w2, device);
    }
    if let Some(ref hp) = ext.head_policy {
        load_linear(&mut model.pol1, &hp.w1, device);
        load_linear(&mut model.pol2, &hp.w2, device);
    }
}

fn ema_linear(tgt: &mut Linear, src: &Linear, decay: f32) {
    let one_m = 1.0 - decay;
    let src_w = src.weight.val().detach();
    tgt.weight = tgt
        .weight
        .clone()
        .map(|w| (w.detach() * decay + src_w * one_m).detach())
        .set_require_grad(false);
    if let (Some(tb), Some(sb)) = (tgt.bias.as_ref(), src.bias.as_ref()) {
        let sb_v = sb.val().detach();
        tgt.bias = Some(
            tb.clone()
                .map(|b| (b.detach() * decay + sb_v * one_m).detach())
                .set_require_grad(false),
        );
    }
}

fn ema_norm(tgt: &mut LayerNorm, src: &LayerNorm, decay: f32) {
    let one_m = 1.0 - decay;
    let sg = src.gamma.val().detach();
    tgt.gamma = tgt
        .gamma
        .clone()
        .map(|g| (g.detach() * decay + sg * one_m).detach())
        .set_require_grad(false);
    if let (Some(tb), Some(sb)) = (tgt.beta.as_ref(), src.beta.as_ref()) {
        let sb_v = sb.val().detach();
        tgt.beta = Some(
            tb.clone()
                .map(|b| (b.detach() * decay + sb_v * one_m).detach())
                .set_require_grad(false),
        );
    }
}

/// Updates EMA target encoder parameters from the online model (`theta_ema = d*ema + (1-d)*online`).
pub fn ema_update_encoder(tgt: &mut NeuralJepaModel, online: &NeuralJepaModel, decay: f32) {
    let d = decay.clamp(0.0, 0.9999);
    ema_linear(&mut tgt.enc1, &online.enc1, d);
    ema_norm(&mut tgt.ln1, &online.ln1, d);
    ema_linear(&mut tgt.enc2, &online.enc2, d);
    ema_norm(&mut tgt.ln2, &online.ln2, d);
    ema_linear(&mut tgt.enc_out, &online.enc_out, d);
    ema_linear(&mut tgt.film_gb, &online.film_gb, d);
    ema_linear(&mut tgt.film_gate, &online.film_gate, d);
    ema_linear(&mut tgt.film_val, &online.film_val, d);
}

#[must_use]
pub fn forward_value_burn(model: &NeuralJepaModel, z: Tensor<2>) -> Tensor<2> {
    let h = gelu(model.val1.forward(z));
    model.val2.forward(h)
}

#[must_use]
pub fn forward_policy_burn(model: &NeuralJepaModel, z: Tensor<2>) -> Tensor<2> {
    let h = gelu(model.pol1.forward(z));
    model.pol2.forward(h)
}
