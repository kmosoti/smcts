use crate::checkpoint::{JepaCheckpoint, NEURAL_CKPT_SCHEMA, NeuralArchConfig, SigRegNormStats};
use crate::embed::LatentVec;
use crate::neural_burn::NeuralJepaModel;
use crate::neural_burn_ext::{
    ExtExportFlags, export_ext_weights, export_film_weights, load_ext_weights, load_film_weights,
};
use crate::neural_codec::{export_linear, export_norm, load_linear, load_norm};
use burn::prelude::Device;

#[allow(clippy::too_many_arguments)]
pub(crate) fn export_checkpoint_ext(
    model: &NeuralJepaModel,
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
    let denoiser_head = export_denoiser
        .then(|| export_linear(&model.denoiser_head, arch.latent_dim, 1))
        .transpose()?;
    let film_params = flags
        .export_film
        .then(|| {
            export_film_weights(
                &model.film_gb,
                &model.film_gate,
                &model.film_val,
                arch.latent_dim,
            )
        })
        .transpose()?;
    let ext = export_ext_weights(model, arch, flags)?;
    Ok(JepaCheckpoint {
        schema: NEURAL_CKPT_SCHEMA.to_string(),
        arch,
        enc1: export_linear(&model.enc1, arch.input_dim, arch.hidden_dim)?,
        ln1: export_norm(&model.ln1)?,
        enc2: export_linear(&model.enc2, arch.hidden_dim, arch.hidden_dim)?,
        ln2: export_norm(&model.ln2)?,
        enc_out: export_linear(&model.enc_out, arch.hidden_dim, arch.latent_dim)?,
        pred1: export_linear(
            &model.pred1,
            arch.latent_dim + arch.action_dim,
            arch.hidden_dim,
        )?,
        pln1: export_norm(&model.pln1)?,
        pred2: export_linear(&model.pred2, arch.hidden_dim, arch.hidden_dim)?,
        pln2: export_norm(&model.pln2)?,
        pred_out: export_linear(&model.pred_out, arch.hidden_dim, arch.latent_dim)?,
        head_rf: export_linear(&model.head_rf, arch.latent_dim, 2)?,
        proj_w,
        proj_lo,
        proj_hi,
        d_cal_quantile,
        d_cal_residuals_count,
        sigreg_stats,
        d_cal_linf_quantile,
        core_mode: if flags.export_film {
            "modulated"
        } else {
            "isolated"
        }
        .to_string(),
        rollout_horizon: 1,
        input_noise_std: 0.0,
        denoiser_weight: 0.0,
        seed: 0,
        feas_temperature: 1.0,
        denoiser_head,
        film_params,
        ext,
    })
}

pub(crate) fn load_model_from_checkpoint(
    ckpt: &JepaCheckpoint,
    device: &Device,
) -> Result<NeuralJepaModel, String> {
    ckpt.validate()?;
    let mut m = NeuralJepaModel::init_seeded(ckpt.arch, device, ckpt.seed);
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
        load_film_weights(
            fp,
            &mut m.film_gb,
            &mut m.film_gate,
            &mut m.film_val,
            device,
        );
    }
    if let Some(ref ext) = ckpt.ext {
        load_ext_weights(&mut m, ext, device);
    }
    Ok(m)
}
