use crate::checkpoint::{DenseWeights, NormWeights};
use crate::world_model::splitmix64;
use burn::module::Param;
use burn::nn::{LayerNorm, Linear};
use burn::prelude::*;
use burn::tensor::TensorData;

pub fn tensor_to_f32<const D: usize>(t: Tensor<D>, tag: &str) -> Result<Vec<f32>, String> {
    let data = t.detach().to_data();
    Ok(data
        .as_slice::<f32>()
        .map_err(|e| format!("export {tag}: {e:?}"))?
        .to_vec())
}

pub fn export_linear(lin: &Linear, rows: usize, cols: usize) -> Result<DenseWeights, String> {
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

pub fn export_norm(ln: &LayerNorm) -> Result<NormWeights, String> {
    let gamma = tensor_to_f32(ln.gamma.val(), "gamma")?;
    let beta = match &ln.beta {
        Some(b) => tensor_to_f32(b.val(), "beta")?,
        None => vec![0.0; gamma.len()],
    };
    Ok(NormWeights { gamma, beta })
}

pub fn load_linear(dst: &mut Linear, src: &DenseWeights, device: &Device) {
    dst.weight = Param::from_tensor(Tensor::<2>::from_data(
        TensorData::new(src.weight.clone(), [src.rows, src.cols]),
        device,
    ));
    dst.bias = Some(Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(src.bias.clone(), [src.cols]),
        device,
    )));
}

pub fn load_norm(dst: &mut LayerNorm, src: &NormWeights, device: &Device) {
    dst.gamma = Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(src.gamma.clone(), [src.gamma.len()]),
        device,
    ));
    dst.beta = Some(Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(src.beta.clone(), [src.beta.len()]),
        device,
    )));
}

pub fn init_linear_seeded(
    dst: &mut Linear,
    rows: usize,
    cols: usize,
    device: &Device,
    seed: &mut u64,
) {
    let scale = (2.0 / (rows + cols).max(1) as f32).sqrt();
    let mut weight = Vec::with_capacity(rows * cols);
    for _ in 0..(rows * cols) {
        *seed = splitmix64(*seed);
        let u1 = (((*seed >> 40) as f32) + 1.0) / 16_777_217.0;
        *seed = splitmix64(*seed);
        let u2 = ((*seed >> 40) as f32) / 16_777_216.0;
        weight.push((-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos() * scale);
    }
    dst.weight = Param::from_tensor(Tensor::<2>::from_data(
        TensorData::new(weight, [rows, cols]),
        device,
    ));
    dst.bias = Some(Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(vec![0.0f32; cols], [cols]),
        device,
    )));
}

pub fn init_norm_ones(dst: &mut LayerNorm, dim: usize, device: &Device) {
    dst.gamma = Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(vec![1.0f32; dim], [dim]),
        device,
    ));
    dst.beta = Some(Param::from_tensor(Tensor::<1>::from_data(
        TensorData::new(vec![0.0f32; dim], [dim]),
        device,
    )));
}
