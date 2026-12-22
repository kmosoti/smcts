use serde::{Deserialize, Serialize};
use smcts_core::{BacktrackMode, CoreConfig, RMinusMode};
use smcts_jepa::{EnergyConfig, EpsilonLevel};
use smcts_verifier::{CrafterTask, ZendoRuleFamily};

pub const BUDGET_LADDER: [u32; 3] = [64, 128, 256];

pub const EPSILON_LEVELS: [EpsilonLevel; 4] = [
    EpsilonLevel::Zero,
    EpsilonLevel::E001,
    EpsilonLevel::E003,
    EpsilonLevel::E010,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AblationConfig {
    B0,
    B1,
    A1,
    A2,
    A3,
    C1,
    C2,
    D1,
    D2,
}

impl AblationConfig {
    pub const ALL: [Self; 9] = [
        Self::B0,
        Self::B1,
        Self::A1,
        Self::A2,
        Self::A3,
        Self::C1,
        Self::C2,
        Self::D1,
        Self::D2,
    ];

    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "B0" => Some(Self::B0),
            "B1" => Some(Self::B1),
            "A1" => Some(Self::A1),
            "A2" => Some(Self::A2),
            "A3" => Some(Self::A3),
            "C1" => Some(Self::C1),
            "C2" => Some(Self::C2),
            "D1" => Some(Self::D1),
            "D2" => Some(Self::D2),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::B0 => "B0",
            Self::B1 => "B1",
            Self::A1 => "A1",
            Self::A2 => "A2",
            Self::A3 => "A3",
            Self::C1 => "C1",
            Self::C2 => "C2",
            Self::D1 => "D1",
            Self::D2 => "D2",
        }
    }

    #[must_use]
    pub const fn r_plus_clamping(self) -> bool {
        !matches!(self, Self::B0)
    }

    #[must_use]
    pub const fn r_minus_mode(self) -> RMinusMode {
        match self {
            Self::B0 | Self::B1 => RMinusMode::None,
            Self::A1 => RMinusMode::AppendOnly,
            Self::A2 | Self::A3 | Self::C1 | Self::C2 | Self::D1 | Self::D2 => {
                RMinusMode::TwoTiered
            }
        }
    }

    #[must_use]
    pub const fn backtrack_mode(self) -> BacktrackMode {
        match self {
            Self::B0 | Self::B1 => BacktrackMode::None,
            Self::A2 => BacktrackMode::NonChrono,
            Self::A1 | Self::A3 | Self::C1 | Self::C2 | Self::D1 | Self::D2 => {
                BacktrackMode::ChronoBt
            }
        }
    }

    #[must_use]
    pub const fn phase_saving(self) -> bool {
        !matches!(self, Self::B0 | Self::B1)
    }

    #[must_use]
    pub const fn cegar_d_max(self) -> u8 {
        match self {
            Self::B0 | Self::B1 | Self::C1 => 0,
            Self::A1 | Self::A2 | Self::A3 | Self::C2 | Self::D1 | Self::D2 => 4,
        }
    }

    #[must_use]
    pub const fn energy_grounded(self) -> bool {
        !matches!(self, Self::D1)
    }

    #[must_use]
    pub const fn conformal_enabled(self) -> bool {
        !matches!(self, Self::B0 | Self::B1 | Self::D1)
    }

    #[must_use]
    pub const fn core_config(self, initial_budget: u32) -> CoreConfig {
        let base = match self {
            Self::B0 => CoreConfig::b0(),
            Self::B1 => CoreConfig::b1(),
            Self::A1 => CoreConfig::a1(),
            Self::A2 => CoreConfig::a2(),
            Self::C1 => CoreConfig::c1(),
            Self::A3 | Self::C2 | Self::D1 | Self::D2 => CoreConfig::a3(),
        };
        CoreConfig {
            initial_budget,
            max_steps: 2048,
            ..base
        }
    }

    #[must_use]
    pub fn energy_config(self, conformal_radius: f32) -> EnergyConfig {
        if self.energy_grounded() {
            let mut cfg = EnergyConfig::grounded_default();
            cfg.conformal_radius = if self.conformal_enabled() {
                conformal_radius.max(0.0)
            } else {
                0.0
            };
            cfg
        } else {
            EnergyConfig::ungrounded_default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EnvKind {
    Crafter,
    Zendo,
}

impl EnvKind {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "crafter" => Some(Self::Crafter),
            "zendo" => Some(Self::Zendo),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Crafter => "crafter",
            Self::Zendo => "zendo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TaskKind {
    Crafter(CrafterTask),
    Zendo(ZendoRuleFamily),
}

impl TaskKind {
    #[must_use]
    pub fn all_tasks() -> Vec<Self> {
        vec![
            Self::Crafter(CrafterTask::WoodTable),
            Self::Crafter(CrafterTask::StonePickaxe),
            Self::Crafter(CrafterTask::IronPickaxe),
            Self::Crafter(CrafterTask::SurvivalHazard),
            Self::Zendo(ZendoRuleFamily::SingleFeature),
            Self::Zendo(ZendoRuleFamily::Conjunctive),
            Self::Zendo(ZendoRuleFamily::RelationalCount),
            Self::Zendo(ZendoRuleFamily::ParityAndColor),
        ]
    }

    #[must_use]
    pub fn baseline_sanity_tasks() -> Vec<Self> {
        vec![
            Self::Crafter(CrafterTask::WoodTable),
            Self::Crafter(CrafterTask::StonePickaxe),
            Self::Zendo(ZendoRuleFamily::SingleFeature),
            Self::Zendo(ZendoRuleFamily::Conjunctive),
        ]
    }

    #[must_use]
    pub const fn env(self) -> EnvKind {
        match self {
            Self::Crafter(_) => EnvKind::Crafter,
            Self::Zendo(_) => EnvKind::Zendo,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Crafter(CrafterTask::WoodTable) => "WoodTable",
            Self::Crafter(CrafterTask::StonePickaxe) => "StonePickaxe",
            Self::Crafter(CrafterTask::IronPickaxe) => "IronPickaxe",
            Self::Crafter(CrafterTask::SurvivalHazard) => "SurvivalHazard",
            Self::Zendo(ZendoRuleFamily::SingleFeature) => "SingleFeature",
            Self::Zendo(ZendoRuleFamily::Conjunctive) => "Conjunctive",
            Self::Zendo(ZendoRuleFamily::RelationalCount) => "RelationalCount",
            Self::Zendo(ZendoRuleFamily::ParityAndColor) => "ParityAndColor",
        }
    }

    #[must_use]
    pub fn parse(env: EnvKind, s: &str) -> Option<Self> {
        let norm = s.trim().to_ascii_lowercase().replace(['_', '-'], "");
        match (env, norm.as_str()) {
            (EnvKind::Crafter, "woodtable") => Some(Self::Crafter(CrafterTask::WoodTable)),
            (EnvKind::Crafter, "stonepickaxe") => Some(Self::Crafter(CrafterTask::StonePickaxe)),
            (EnvKind::Crafter, "ironpickaxe") => Some(Self::Crafter(CrafterTask::IronPickaxe)),
            (EnvKind::Crafter, "survivalhazard") => {
                Some(Self::Crafter(CrafterTask::SurvivalHazard))
            }
            (EnvKind::Zendo, "singlefeature") => Some(Self::Zendo(ZendoRuleFamily::SingleFeature)),
            (EnvKind::Zendo, "conjunctive") => Some(Self::Zendo(ZendoRuleFamily::Conjunctive)),
            (EnvKind::Zendo, "relationalcount") => {
                Some(Self::Zendo(ZendoRuleFamily::RelationalCount))
            }
            (EnvKind::Zendo, "parityandcolor") => {
                Some(Self::Zendo(ZendoRuleFamily::ParityAndColor))
            }
            _ => None,
        }
    }

    #[must_use]
    pub const fn default_for(env: EnvKind) -> Self {
        match env {
            EnvKind::Crafter => Self::Crafter(CrafterTask::WoodTable),
            EnvKind::Zendo => Self::Zendo(ZendoRuleFamily::SingleFeature),
        }
    }

    #[must_use]
    pub const fn is_long_horizon(self) -> bool {
        matches!(
            self,
            Self::Crafter(
                CrafterTask::StonePickaxe | CrafterTask::IronPickaxe | CrafterTask::SurvivalHazard
            ) | Self::Zendo(
                ZendoRuleFamily::Conjunctive
                    | ZendoRuleFamily::RelationalCount
                    | ZendoRuleFamily::ParityAndColor
            )
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunSpec {
    pub task: TaskKind,
    pub config: AblationConfig,
    pub epsilon: EpsilonLevel,
    pub budget: u32,
    pub seed: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlMode {
    #[default]
    Neural,
    Random,
    Untrained,
    NoEnergy,
    Oracle,
}

impl ControlMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Neural => "neural",
            Self::Random => "RANDOM",
            Self::Untrained => "UNTRAINED",
            Self::NoEnergy => "NO_ENERGY",
            Self::Oracle => "ORACLE",
        }
    }

    #[must_use]
    pub const fn allow_oracle_fallback(self) -> bool {
        matches!(self, Self::Oracle)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetAnchorMode {
    #[default]
    Subgoal,
    Terminal,
    Current,
}

impl TargetAnchorMode {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "subgoal" | "target" => Some(Self::Subgoal),
            "terminal" | "goal" => Some(Self::Terminal),
            "current" | "self" => Some(Self::Current),
            _ => None,
        }
    }
}
