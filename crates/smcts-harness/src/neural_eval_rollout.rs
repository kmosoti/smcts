use crate::neural_backend::{NeuralPerfCounters, compute_ensemble_disagreement};
use crate::neural_eval::NeuralCemPlanInput;
use smcts_jepa::NEURAL_LATENT_DIM;

pub(crate) struct RolloutEvalData {
    pub z_end: Vec<[f32; NEURAL_LATENT_DIM]>,
    pub rew_sums: Vec<f32>,
    pub step_rew_sums: Vec<f32>,
    pub phi_end: Vec<f32>,
    pub min_feas: Vec<f32>,
    pub log_feas_sums: Vec<f32>,
    pub value_end: Vec<f32>,
    pub den_sums: Vec<f32>,
    pub dis_sums: Vec<f32>,
    pub ood_flags: Vec<bool>,
    pub evals: usize,
    pub max_disagreement: f32,
}

pub(crate) fn rollout_sequences(
    inp: &NeuralCemPlanInput<'_>,
    seqs: &[Vec<usize>],
    phi_0: f32,
    norm_cap: f32,
    perf: &mut NeuralPerfCounters,
) -> Result<RolloutEvalData, String> {
    let samples = seqs.len();
    let h = seqs.first().map_or(0, Vec::len);
    #[cfg(feature = "neural-burn")]
    if inp.ensemble.is_empty()
        && let Some(g) =
            inp.backend
                .rollout_cem_gpu(inp.z_curr, seqs, inp.domain_id, norm_cap, perf)?
    {
        return Ok(RolloutEvalData {
            z_end: g.z_end,
            rew_sums: g.rew_sums,
            step_rew_sums: g.step_rew_sums,
            phi_end: g.phi_end,
            min_feas: g.min_feas,
            log_feas_sums: g.log_feas_sums,
            value_end: g.value_end,
            den_sums: g.den_sums,
            dis_sums: vec![0.0; samples],
            ood_flags: g.ood_flags,
            evals: samples * h,
            max_disagreement: 0.0,
        });
    }
    let mut z_batch = vec![*inp.z_curr; samples];
    let mut rew_sums = vec![0.0f32; samples];
    let mut step_rew_sums = vec![0.0f32; samples];
    let mut phi_end = vec![phi_0; samples];
    let mut min_feas = vec![1.0f32; samples];
    let mut log_feas_sums = vec![0.0f32; samples];
    let mut value_end = vec![0.0f32; samples];
    let mut den_sums = vec![0.0f32; samples];
    let mut dis_sums = vec![0.0f32; samples];
    let mut ood_flags = vec![false; samples];
    let mut evals = 0usize;
    let mut max_disagreement = 0.0f32;

    for t in 0..h {
        let step_acts: Vec<usize> = seqs.iter().map(|s| s[t]).collect();
        let preds = inp
            .backend
            .predict_batch_domain(&z_batch, &step_acts, inp.domain_id, perf)?;
        evals += preds.len();
        if !inp.ensemble.is_empty() {
            let mut all_p = Vec::with_capacity(1 + inp.ensemble.len());
            all_p.push(preds.clone());
            for peer in inp.ensemble {
                let pp = peer.predict_batch_domain(&z_batch, &step_acts, inp.domain_id, perf)?;
                evals += pp.len();
                all_p.push(pp);
            }
            for (i, &dv) in compute_ensemble_disagreement(&all_p).iter().enumerate() {
                dis_sums[i] += dv;
                max_disagreement = max_disagreement.max(dv);
            }
        }
        for (i, pred) in preds.into_iter().enumerate() {
            z_batch[i] = pred.z_next;
            rew_sums[i] += pred.reward + 0.2 * pred.progress_readout;
            step_rew_sums[i] += pred.reward;
            phi_end[i] = pred.progress_readout;
            min_feas[i] = min_feas[i].min(pred.feasibility_prob);
            log_feas_sums[i] += pred.feasibility_prob.max(1e-3).ln();
            value_end[i] = pred.value;
            den_sums[i] += pred.denoiser_penalty;
            let z_norm = z_batch[i].iter().map(|&v| v * v).sum::<f32>().sqrt();
            if z_norm > norm_cap {
                ood_flags[i] = true;
            }
        }
    }
    Ok(RolloutEvalData {
        z_end: z_batch,
        rew_sums,
        step_rew_sums,
        phi_end,
        min_feas,
        log_feas_sums,
        value_end,
        den_sums,
        dis_sums,
        ood_flags,
        evals,
        max_disagreement,
    })
}
