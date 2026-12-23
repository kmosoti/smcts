use crate::a2ui::BackjumpArc;
use crate::a2ui_build::{build_symbolic_strata, emit_step_frame, zendo_env_model};
use crate::config::AblationConfig;
use crate::live_emitter::LiveEmitter;
use crate::neural_eval::{NeuralCemResult, build_neural_latent_model};
use serde::{Deserialize, Serialize};
use smcts_bridge::CellRegistry;
use smcts_core::SmctsCore;
use smcts_jepa::{ExclusionBox, LatentVec, NEURAL_LATENT_DIM};
use smcts_verifier::{ZendoRuleFamily, ZendoSnapshot};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrafterEpisodeDiag {
    pub task: String,
    pub config: String,
    pub seed: u64,
    pub budget: u32,
    pub solved: bool,
    pub steps: u32,
    pub highest_milestone: u8,
    pub rejected_plans: u32,
    pub prefix_steps_executed: u32,
    pub r_minus_blocks: u32,
    pub cegar_splits: u32,
}

#[must_use]
pub fn summarize_milestones(diags: &[CrafterEpisodeDiag], max_budget: u32) -> serde_json::Value {
    let mut by_task: BTreeMap<String, Vec<&CrafterEpisodeDiag>> = BTreeMap::new();
    let mut hist: BTreeMap<String, usize> = BTreeMap::new();
    for d in diags.iter().filter(|d| d.budget == max_budget) {
        by_task.entry(d.task.clone()).or_default().push(d);
        *hist.entry(format!("m{}", d.highest_milestone)).or_insert(0) += 1;
    }
    let mut task_stats = serde_json::Map::new();
    for (task, list) in by_task {
        let n = list.len().max(1) as f64;
        let solved = list.iter().filter(|d| d.solved).count();
        let mean_m = list
            .iter()
            .map(|d| f64::from(d.highest_milestone))
            .sum::<f64>()
            / n;
        let mean_rej = list
            .iter()
            .map(|d| f64::from(d.rejected_plans))
            .sum::<f64>()
            / n;
        let mean_pref = list
            .iter()
            .map(|d| f64::from(d.prefix_steps_executed))
            .sum::<f64>()
            / n;
        let mean_rm = list
            .iter()
            .map(|d| f64::from(d.r_minus_blocks))
            .sum::<f64>()
            / n;
        let mean_sp = list.iter().map(|d| f64::from(d.cegar_splits)).sum::<f64>() / n;
        task_stats.insert(
            task,
            serde_json::json!({
                "episodes": list.len(),
                "solved": solved,
                "mean_highest_milestone": mean_m,
                "mean_rejected_plans": mean_rej,
                "mean_prefix_steps": mean_pref,
                "mean_r_minus_blocks": mean_rm,
                "mean_cegar_splits": mean_sp,
            }),
        );
    }
    serde_json::json!({
        "histogram": hist,
        "by_task": task_stats,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn emit_zendo_step_frame(
    em: &mut LiveEmitter,
    backend_name: &str,
    family: ZendoRuleFamily,
    cfg_label: &str,
    cur_snap: &ZendoSnapshot,
    core: &SmctsCore,
    registry: &CellRegistry,
    last_cut: Option<BackjumpArc>,
    z_neural: &[f32; NEURAL_LATENT_DIM],
    z_cell: &LatentVec,
    mu_prior: &LatentVec,
    cem_res: &NeuralCemResult,
    exclusions: &[ExclusionBox],
    config: AblationConfig,
    margin: f32,
    ood_events: usize,
) {
    let cl = build_neural_latent_model(
        z_neural, z_cell, mu_prior, cem_res, exclusions, config, margin, ood_events,
    );
    emit_step_frame(
        Some(em),
        0,
        "neural_zendo_step",
        "ZendoBoard",
        zendo_env_model(cur_snap),
        build_symbolic_strata(core, registry, last_cut),
        cl,
        format!("neural:{backend_name}/{family:?} {cfg_label}"),
        cfg_label,
        0.0,
        cur_snap.solved,
        serde_json::json!({"step": cur_snap.step, "backend": backend_name}),
    );
}
