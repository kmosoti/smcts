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
