use crate::config::{ControlMode, ExecMode, TargetAnchorMode, ZendoMaskMode, ZendoPlannerMode};
use smcts_jepa::{JepaCheckpoint, NEURAL_LATENT_DIM, NeuralStepOutput, OBS_INPUT_DIM};
use std::time::Instant;

#[derive(Debug, Default, Clone, Copy)]
pub struct NeuralPerfCounters {
    pub encode_calls: usize,
    pub batch_calls: usize,
    pub infer_ns: u64,
    pub disagreement_stops: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct NeuralRunOptions {
    pub annealed: bool,
    pub control_mode: ControlMode,
    pub target_anchor: TargetAnchorMode,
    pub denoiser_weight: f32,
    pub disagreement_threshold: f32,
    pub cem_horizon: usize,
    pub potential_shaping: bool,
    pub label_override: Option<&'static str>,
    pub use_anchor: Option<bool>,
    pub use_exclusions: Option<bool>,
    pub use_hints: Option<bool>,
    pub zendo_mask: ZendoMaskMode,
    pub exec_mode: ExecMode,
    pub zendo_planner: ZendoPlannerMode,
    pub value_weight: f32,
    pub policy_weight: f32,
    pub feas_log_weight: f32,
    /// How Crafter actions are chosen; Zendo keeps its own planner setting.
    pub planner: crate::neural_guided::PlannerOptions,
}

impl Default for NeuralRunOptions {
    fn default() -> Self {
        Self {
            annealed: false,
            control_mode: ControlMode::Neural,
            target_anchor: TargetAnchorMode::Subgoal,
            denoiser_weight: 0.0,
            disagreement_threshold: 0.0,
            cem_horizon: 0,
            potential_shaping: false,
            label_override: None,
            use_anchor: None,
            use_exclusions: None,
            use_hints: None,
            zendo_mask: ZendoMaskMode::None,
            exec_mode: ExecMode::OpenLoop,
            zendo_planner: ZendoPlannerMode::Cem,
            value_weight: 0.0,
            policy_weight: 0.0,
            feas_log_weight: 0.0,
            planner: crate::neural_guided::PlannerOptions::default(),
        }
    }
}

impl NeuralRunOptions {
    #[must_use]
    pub fn config_label(self, base: crate::config::AblationConfig) -> &'static str {
        if let Some(lbl) = self.label_override {
            lbl
        } else if self.annealed {
            "D2_ANNEALED"
        } else {
            base.as_str()
        }
    }

    #[must_use]
    pub const fn eff_use_anchor(self, base: crate::config::AblationConfig) -> bool {
        match self.use_anchor {
            Some(v) => v,
            None => base.r_plus_clamping(),
        }
    }

    #[must_use]
    pub const fn eff_use_exclusions(self, base: crate::config::AblationConfig) -> bool {
        match self.use_exclusions {
            Some(v) => v,
            None => base.r_plus_clamping(),
        }
    }

    #[must_use]
    pub const fn eff_use_hints(self, base: crate::config::AblationConfig) -> bool {
        match self.use_hints {
            Some(v) => v,
            None => base.phase_saving(),
        }
    }
}

pub enum NeuralBackend<'a> {
    Cpu(&'a JepaCheckpoint),
    #[cfg(feature = "neural-burn")]
    Burn {
        ckpt: &'a JepaCheckpoint,
        rt: &'a smcts_jepa::neural_runtime::NeuralBurnRuntime,
    },
}

impl<'a> NeuralBackend<'a> {
    #[must_use]
    pub const fn ckpt(&self) -> &'a JepaCheckpoint {
        match self {
            Self::Cpu(c) => c,
            #[cfg(feature = "neural-burn")]
            Self::Burn { ckpt, .. } => ckpt,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Cpu(_) => "cpu",
            #[cfg(feature = "neural-burn")]
            Self::Burn { rt, .. } => {
                if rt.is_cuda() {
                    "burn-cuda"
                } else {
                    "burn-flex"
                }
            }
        }
    }

    pub fn encode(
        &self,
        obs: &[f32; OBS_INPUT_DIM],
        perf: &mut NeuralPerfCounters,
    ) -> Result<[f32; NEURAL_LATENT_DIM], String> {
        self.encode_domain(obs, 0, perf)
    }

    pub fn encode_domain(
        &self,
        obs: &[f32; OBS_INPUT_DIM],
        domain_id: u8,
        perf: &mut NeuralPerfCounters,
    ) -> Result<[f32; NEURAL_LATENT_DIM], String> {
        self.encode_slice(obs, domain_id, perf)
    }

    pub fn encode_slice(
        &self,
        obs: &[f32],
        domain_id: u8,
        perf: &mut NeuralPerfCounters,
    ) -> Result<[f32; NEURAL_LATENT_DIM], String> {
        let t0 = Instant::now();
        let out: [f32; NEURAL_LATENT_DIM] = match self {
            Self::Cpu(c) => c.encode_cpu_slice(obs, domain_id),
            #[cfg(feature = "neural-burn")]
            Self::Burn { rt, .. } => rt.encode_single_slice(obs, domain_id)?,
        };
        perf.encode_calls += 1;
        perf.infer_ns += t0.elapsed().as_nanos() as u64;
        Ok(out)
    }

    pub fn predict_policy_domain(
        &self,
        z: &[f32; NEURAL_LATENT_DIM],
        domain_id: u8,
        perf: &mut NeuralPerfCounters,
    ) -> Result<Option<Vec<f32>>, String> {
        let t0 = Instant::now();
        let out = match self {
            Self::Cpu(c) => c.predict_policy_cpu(z, domain_id),
            #[cfg(feature = "neural-burn")]
            Self::Burn { rt, .. } => rt.predict_policy_domain(z, domain_id)?,
        };
        if out.is_some() {
            perf.infer_ns += t0.elapsed().as_nanos() as u64;
        }
        Ok(out)
    }

    #[cfg(feature = "neural-burn")]
    pub fn rollout_cem_gpu(
        &self,
        z_curr: &[f32; NEURAL_LATENT_DIM],
        seqs: &[Vec<usize>],
        domain_id: u8,
        norm_cap: f32,
        perf: &mut NeuralPerfCounters,
    ) -> Result<Option<smcts_jepa::neural_runtime::GpuRolloutSummary>, String> {
        match self {
            Self::Cpu(_) => Ok(None),
            Self::Burn { rt, .. } => {
                let t0 = Instant::now();
                let res = rt.rollout_cem_gpu(z_curr, seqs, domain_id, norm_cap)?;
                perf.batch_calls += 1;
                perf.infer_ns += t0.elapsed().as_nanos() as u64;
                Ok(Some(res))
            }
        }
    }

    pub fn predict_batch(
        &self,
        z_batch: &[[f32; NEURAL_LATENT_DIM]],
        actions: &[usize],
        perf: &mut NeuralPerfCounters,
    ) -> Result<Vec<NeuralStepOutput>, String> {
        self.predict_batch_domain(z_batch, actions, 0, perf)
    }

    pub fn predict_batch_domain(
        &self,
        z_batch: &[[f32; NEURAL_LATENT_DIM]],
        actions: &[usize],
        domain_id: u8,
        perf: &mut NeuralPerfCounters,
    ) -> Result<Vec<NeuralStepOutput>, String> {
        let t0 = Instant::now();
        let out: Vec<NeuralStepOutput> = match self {
            Self::Cpu(c) => z_batch
                .iter()
                .zip(actions.iter())
                .map(|(z, &a)| c.predict_step_cpu_domain(z, a, domain_id))
                .collect(),
            #[cfg(feature = "neural-burn")]
            Self::Burn { rt, .. } => rt.predict_batch_domain(z_batch, actions, domain_id)?,
        };
        perf.batch_calls += 1;
        perf.infer_ns += t0.elapsed().as_nanos() as u64;
        Ok(out)
    }
}

/// Computes per-sample latent variance across ensemble members (`N5` disagreement stopping).
#[must_use]
pub fn compute_ensemble_disagreement(member_preds: &[Vec<NeuralStepOutput>]) -> Vec<f32> {
    let m = member_preds.len();
    if m < 2 {
        return member_preds
            .first()
            .map_or_else(Vec::new, |v| vec![0.0f32; v.len()]);
    }
    let b = member_preds[0].len();
    let mut out = vec![0.0f32; b];
    let inv_m = 1.0 / (m as f32);
    for (i, slot) in out.iter_mut().enumerate() {
        let mut mean = [0.0f32; NEURAL_LATENT_DIM];
        for pred in member_preds {
            if let Some(p) = pred.get(i) {
                for (dst, &v) in mean.iter_mut().zip(p.z_next.iter()) {
                    *dst += v * inv_m;
                }
            }
        }
        let mut var = 0.0f32;
        for pred in member_preds {
            if let Some(p) = pred.get(i) {
                for (&v, &mu) in p.z_next.iter().zip(mean.iter()) {
                    let d = v - mu;
                    var += d * d;
                }
            }
        }
        *slot = var * inv_m;
    }
    out
}
