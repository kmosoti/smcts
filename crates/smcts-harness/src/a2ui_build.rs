use crate::a2ui::{
    A2UI_VERSION, A2uiDataModel, A2uiFrame, BackjumpArc, ContinuousLatentModel, EnvironmentModel,
    InventoryView, PilotStreamModel, SymbolicStrataModel, VitalsView, ZendoKoanView,
    ZendoPieceView, default_components,
};
use crate::live_emitter::LiveEmitter;
use smcts_bridge::CellRegistry;
use smcts_core::SmctsCore;
use smcts_core::provenance::AtomKind;
use smcts_core::types::Lit;
use smcts_jepa::{CemOutcome, EnergyConfig, ExclusionBox, LatentVec, evaluate_energy};
use smcts_verifier::{CrafterEnv, CrafterSnapshot, ZendoSnapshot};
use std::collections::BTreeMap;
use std::thread;
use std::time::Duration;

fn format_lit(core: &SmctsCore, lit: Lit) -> String {
    let sign = if lit.is_pos() { "" } else { "!" };
    match core.arena().kind(lit.var()) {
        Some(AtomKind::Fluent(st, fid)) => format!("{sign}F({},{})", st.0, fid.0),
        Some(AtomKind::Action(st, aid)) => format!("{sign}A({},{})", st.0, aid.0),
        Some(AtomKind::Cell(cid)) => format!("{sign}C({})", cid.0),
        Some(AtomKind::AuxMutex(st, k)) => format!("{sign}X({},{})", st.0, k),
        None => format!("{sign}v{}", lit.var().0),
    }
}

#[must_use]
pub fn crafter_env_model(env: &CrafterEnv, snap: &CrafterSnapshot) -> EnvironmentModel {
    let mut tiles = Vec::with_capacity(usize::from(snap.width) * usize::from(snap.height));
    for y in 0..snap.height {
        for x in 0..snap.width {
            tiles.push(env.tile_at(x, y) as u8);
        }
    }
    EnvironmentModel::Crafter {
        task: format!("{:?}", snap.task),
        width: snap.width,
        height: snap.height,
        tiles,
        player_x: snap.player_x,
        player_y: snap.player_y,
        facing: format!("{:?}", snap.facing),
        step: snap.step,
        max_steps: snap.max_steps,
        solved: snap.solved,
        alive: snap.alive,
        task_progress_pct: snap.task_progress_pct,
        inventory: InventoryView {
            wood: snap.inventory.wood,
            stone: snap.inventory.stone,
            coal: snap.inventory.coal,
            iron: snap.inventory.iron,
            wood_pickaxe: snap.inventory.wood_pickaxe,
            stone_pickaxe: snap.inventory.stone_pickaxe,
            iron_pickaxe: snap.inventory.iron_pickaxe,
            wood_sword: snap.inventory.wood_sword,
        },
        vitals: VitalsView {
            health: snap.vitals.health,
            food: snap.vitals.food,
            drink: snap.vitals.drink,
            energy: snap.vitals.energy,
        },
    }
}

#[must_use]
pub fn zendo_env_model(snap: &ZendoSnapshot) -> EnvironmentModel {
    let koans = snap
        .history
        .iter()
        .rev()
        .take(8)
        .rev()
        .map(|lk| ZendoKoanView {
            pieces: lk
                .koan
                .pieces
                .iter()
                .map(|p| ZendoPieceView {
                    color: format!("{:?}", p.color),
                    size: format!("{:?}", p.size),
                    shape: format!("{:?}", p.shape),
                    orientation: format!("{:?}", p.orientation),
                    grounded: p.grounded,
                })
                .collect(),
            follows_rule: lk.follows_rule,
        })
        .collect();
    EnvironmentModel::Zendo {
        family: format!("{:?}", snap.family),
        step: snap.step,
        max_steps: snap.max_steps,
        solved: snap.solved,
        consistent_rule_count: snap.consistent_rule_count,
        active_hypothesis: snap.active_hypothesis.map(|h| format!("{h:?}")),
        koans,
    }
}

#[must_use]
pub fn build_symbolic_strata(
    core: &SmctsCore,
    registry: &CellRegistry,
    last_cut: Option<BackjumpArc>,
) -> SymbolicStrataModel {
    let trail = core.trail().entries();
    let r_plus_lits = trail
        .iter()
        .rev()
        .take(12)
        .rev()
        .map(|e| format_lit(core, e.lit))
        .collect();
    let r_core_clauses = core
        .neg_core()
        .clauses()
        .iter()
        .rev()
        .take(6)
        .rev()
        .map(|c| {
            c.lits
                .iter()
                .map(|&l| format_lit(core, l))
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .collect();
    let max_depth = registry
        .active_cells()
        .iter()
        .map(|c| c.depth)
        .max()
        .unwrap_or(0);
    SymbolicStrataModel {
        mode: format!("{:?}", core.mode()),
        stage: core.stage().0,
        budget: core.budget(),
        r_plus_depth: trail.len(),
        r_plus_lits,
        r_core_count: core.neg_core().len(),
        r_core_clauses,
        r_cache_count: core.neg_cache().len(),
        cache_evictions: core.neg_cache().eviction_count(),
        last_cut,
        cegar_splits: core.stats().cegar_splits,
        cegar_depth: max_depth,
    }
}

#[must_use]
pub fn build_continuous_latent(
    z_curr: &LatentVec,
    mu_prior: &LatentVec,
    anchor: &LatentVec,
    exclusions: &[ExclusionBox],
    cem_out: &CemOutcome,
    energy_cfg: &EnergyConfig,
    ood_events: usize,
) -> ContinuousLatentModel {
    let d2_sq: f32 = z_curr
        .iter()
        .zip(mu_prior.iter())
        .map(|(&a, &b)| (a - b) * (a - b))
        .sum();
    let e_prior = if energy_cfg.grounded {
        0.5 * energy_cfg.manifold_weight.max(0.0) * d2_sq
    } else {
        0.0
    };
    let e_total = evaluate_energy(z_curr, mu_prior, Some(anchor), exclusions, energy_cfg);
    let e_no_rep = evaluate_energy(z_curr, mu_prior, Some(anchor), &[], energy_cfg);
    let e_repulse = (e_total - e_no_rep).max(0.0);
    let z_norm = z_curr.iter().map(|&v| v * v).sum::<f32>().sqrt();

    let cem_samples_2d = cem_out
        .candidates
        .iter()
        .take(12)
        .map(|c| {
            [
                c.terminal_z[0],
                c.terminal_z[1],
                if c.is_ood { 1.0 } else { 0.0 },
            ]
        })
        .collect();
    let exclusions_2d = exclusions
        .iter()
        .map(|b| [b.lo[0], b.lo[1], b.hi[0], b.hi[1]])
        .collect();

    ContinuousLatentModel {
        z_current_2d: [z_curr[0], z_curr[1]],
        mu_prior_2d: [mu_prior[0], mu_prior[1]],
        goal_anchor_2d: [anchor[0], anchor[1]],
        cem_samples_2d,
        exclusions_2d,
        e_prior,
        e_repulse,
        energy_norm: e_total,
        z_norm,
        conformal_radius: energy_cfg.conformal_radius,
        ood_events,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn emit_step_frame(
    emitter: Option<&mut LiveEmitter>,
    step_delay_ms: u64,
    kind: &str,
    comp_kind: &str,
    environment: EnvironmentModel,
    symbolic_strata: SymbolicStrataModel,
    continuous_latent: ContinuousLatentModel,
    label: String,
    cfg_str: &str,
    eps: f64,
    solved_flag: bool,
    payload: serde_json::Value,
) {
    let Some(em) = emitter else { return };
    let mut frame = A2uiFrame {
        version: A2UI_VERSION.to_string(),
        seq: 0,
        timestamp_ms: 0,
        surface_id: "smcts-live".to_string(),
        components: default_components(comp_kind),
        data_model: A2uiDataModel {
            environment,
            symbolic_strata,
            continuous_latent,
            pilot_stream: PilotStreamModel {
                completed_runs: usize::from(solved_flag),
                total_runs: 1,
                current_label: label.clone(),
                current_config: cfg_str.to_string(),
                current_epsilon: eps,
                solved_count: usize::from(solved_flag),
                solve_rate_by_config: BTreeMap::new(),
                recent_events: vec![label],
            },
        },
    };
    let _ = em.emit_frame(kind, &mut frame, payload);
    if step_delay_ms > 0 {
        thread::sleep(Duration::from_millis(step_delay_ms));
    }
}
