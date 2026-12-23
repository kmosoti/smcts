use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlMode {
    #[default]
    Neural,
    Random,
    RandomStep,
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
            Self::RandomStep => "RANDOM_STEP",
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
pub enum ZendoMaskMode {
    #[default]
    None,
    RefutedOnly,
    ClueConsistent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetAnchorMode {
    #[default]
    Subgoal,
    Terminal,
    Current,
    None,
}

impl TargetAnchorMode {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "subgoal" | "target" => Some(Self::Subgoal),
            "terminal" | "goal" => Some(Self::Terminal),
            "current" | "self" => Some(Self::Current),
            "none" | "off" => Some(Self::None),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecMode {
    #[default]
    OpenLoop,
    Prefix,
    Receding,
}

impl ExecMode {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "open-loop" | "openloop" => Some(Self::OpenLoop),
            "prefix" => Some(Self::Prefix),
            "receding" | "mpc" => Some(Self::Receding),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenLoop => "open-loop",
            Self::Prefix => "prefix",
            Self::Receding => "receding",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZendoPlannerMode {
    #[default]
    Cem,
    Exact,
}

impl ZendoPlannerMode {
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cem" => Some(Self::Cem),
            "exact" | "enum" => Some(Self::Exact),
            _ => None,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cem => "cem",
            Self::Exact => "exact",
        }
    }
}
