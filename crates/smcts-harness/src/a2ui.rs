use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const A2UI_VERSION: &str = "a2ui.smcts.v1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct A2uiFrame {
    pub version: String,
    pub seq: u64,
    pub timestamp_ms: u64,
    pub surface_id: String,
    pub components: Vec<A2uiComponent>,
    pub data_model: A2uiDataModel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct A2uiComponent {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub bind: String,
    pub children: Vec<A2uiComponent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct A2uiDataModel {
    pub environment: EnvironmentModel,
    pub symbolic_strata: SymbolicStrataModel,
    pub continuous_latent: ContinuousLatentModel,
    pub pilot_stream: PilotStreamModel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryView {
    pub wood: u8,
    pub stone: u8,
    pub coal: u8,
    pub iron: u8,
    pub wood_pickaxe: u8,
    pub stone_pickaxe: u8,
    pub iron_pickaxe: u8,
    pub wood_sword: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VitalsView {
    pub health: u8,
    pub food: u8,
    pub drink: u8,
    pub energy: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZendoPieceView {
    pub color: String,
    pub size: String,
    pub shape: String,
    pub orientation: String,
    pub grounded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZendoKoanView {
    pub pieces: Vec<ZendoPieceView>,
    pub follows_rule: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "env", rename_all = "snake_case")]
pub enum EnvironmentModel {
    Crafter {
        task: String,
        width: u8,
        height: u8,
        tiles: Vec<u8>,
        player_x: u8,
        player_y: u8,
        facing: String,
        step: u16,
        max_steps: u16,
        solved: bool,
        alive: bool,
        task_progress_pct: u8,
        inventory: InventoryView,
        vitals: VitalsView,
    },
    Zendo {
        family: String,
        step: u16,
        max_steps: u16,
        solved: bool,
        consistent_rule_count: usize,
        active_hypothesis: Option<String>,
        koans: Vec<ZendoKoanView>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackjumpArc {
    pub conflict_level: u32,
    pub jump_level: u32,
    pub asserting_lit: String,
    pub lbd: u16,
    pub chrono: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolicStrataModel {
    pub mode: String,
    pub stage: u16,
    pub budget: u32,
    pub r_plus_depth: usize,
    pub r_plus_lits: Vec<String>,
    pub r_core_count: usize,
    pub r_core_clauses: Vec<String>,
    pub r_cache_count: usize,
    pub cache_evictions: u64,
    pub last_cut: Option<BackjumpArc>,
    pub cegar_splits: u32,
    pub cegar_depth: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContinuousLatentModel {
    pub z_current_2d: [f32; 2],
    pub mu_prior_2d: [f32; 2],
    pub goal_anchor_2d: [f32; 2],
    pub cem_samples_2d: Vec<[f32; 3]>,
    pub exclusions_2d: Vec<[f32; 4]>,
    pub e_prior: f32,
    pub e_repulse: f32,
    pub energy_norm: f32,
    pub z_norm: f32,
    pub conformal_radius: f32,
    pub ood_events: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PilotStreamModel {
    pub completed_runs: usize,
    pub total_runs: usize,
    pub current_label: String,
    pub current_config: String,
    pub current_epsilon: f64,
    pub solved_count: usize,
    pub solve_rate_by_config: BTreeMap<String, f64>,
    pub recent_events: Vec<String>,
}

#[must_use]
pub fn default_components(env_kind: &str) -> Vec<A2uiComponent> {
    vec![
        A2uiComponent {
            id: "env".to_string(),
            kind: env_kind.to_string(),
            title: "Environment".to_string(),
            bind: "environment".to_string(),
            children: Vec::new(),
        },
        A2uiComponent {
            id: "strata".to_string(),
            kind: "StrataPanel".to_string(),
            title: "Symbolic Strata (R+ / R- / R^pi)".to_string(),
            bind: "symbolic_strata".to_string(),
            children: Vec::new(),
        },
        A2uiComponent {
            id: "latent".to_string(),
            kind: "LatentPlot2D".to_string(),
            title: "Continuous R^24 Projection & I5 Energy".to_string(),
            bind: "continuous_latent".to_string(),
            children: Vec::new(),
        },
        A2uiComponent {
            id: "pilot".to_string(),
            kind: "PilotStream".to_string(),
            title: "Pilot & Event Stream".to_string(),
            bind: "pilot_stream".to_string(),
            children: Vec::new(),
        },
    ]
}

#[must_use]
pub fn bootstrap_frame() -> A2uiFrame {
    A2uiFrame {
        version: A2UI_VERSION.to_string(),
        seq: 0,
        timestamp_ms: 0,
        surface_id: "smcts-live".to_string(),
        components: default_components("Grid2D"),
        data_model: A2uiDataModel {
            environment: EnvironmentModel::Crafter {
                task: "Waiting".to_string(),
                width: 16,
                height: 16,
                tiles: vec![1; 256],
                player_x: 8,
                player_y: 8,
                facing: "Right".to_string(),
                step: 0,
                max_steps: 256,
                solved: false,
                alive: true,
                task_progress_pct: 0,
                inventory: InventoryView {
                    wood: 0,
                    stone: 0,
                    coal: 0,
                    iron: 0,
                    wood_pickaxe: 0,
                    stone_pickaxe: 0,
                    iron_pickaxe: 0,
                    wood_sword: 0,
                },
                vitals: VitalsView {
                    health: 9,
                    food: 9,
                    drink: 9,
                    energy: 9,
                },
            },
            symbolic_strata: SymbolicStrataModel {
                mode: "Propose".to_string(),
                stage: 0,
                budget: 64,
                r_plus_depth: 0,
                r_plus_lits: Vec::new(),
                r_core_count: 0,
                r_core_clauses: Vec::new(),
                r_cache_count: 0,
                cache_evictions: 0,
                last_cut: None,
                cegar_splits: 0,
                cegar_depth: 0,
            },
            continuous_latent: ContinuousLatentModel {
                z_current_2d: [0.5, 0.5],
                mu_prior_2d: [0.5, 0.5],
                goal_anchor_2d: [0.5, 0.5],
                cem_samples_2d: Vec::new(),
                exclusions_2d: Vec::new(),
                e_prior: 0.0,
                e_repulse: 0.0,
                energy_norm: 0.0,
                z_norm: 0.0,
                conformal_radius: 0.0,
                ood_events: 0,
            },
            pilot_stream: PilotStreamModel {
                completed_runs: 0,
                total_runs: 0,
                current_label: "waiting for frames".to_string(),
                current_config: "A3".to_string(),
                current_epsilon: 0.0,
                solved_count: 0,
                solve_rate_by_config: BTreeMap::new(),
                recent_events: Vec::new(),
            },
        },
    }
}
