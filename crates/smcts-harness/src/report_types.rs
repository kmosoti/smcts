use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HypothesisStatus {
    Supported,
    Falsified,
    Inconclusive,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BootstrapCi {
    pub n_pairs: usize,
    pub mean: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub status: HypothesisStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HypothesisEvaluation {
    pub hypothesis: String,
    pub comparison: String,
    pub epsilon: f64,
    pub primary_metric: String,
    pub status: HypothesisStatus,
    pub primary_ci: BootstrapCi,
    pub delta_solve: Option<BootstrapCi>,
    pub delta_eval_saved: Option<BootstrapCi>,
    pub delta_ood_saved: Option<BootstrapCi>,
    pub delta_symbolic_cpu_ns: Option<BootstrapCi>,
    pub solve_rate: Option<f64>,
    #[serde(default)]
    pub n_clusters: usize,
    #[serde(default)]
    pub p_raw: f64,
    #[serde(default)]
    pub p_holm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias_of: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<String>,
    #[serde(default)]
    pub wins: usize,
    #[serde(default)]
    pub losses: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PilotReport {
    pub total_records: usize,
    pub n_boot: usize,
    pub evaluations: Vec<HypothesisEvaluation>,
}

pub(crate) const CORE_SPECS: [(&str, &str, &str); 6] = [
    ("H1", "B1", "B0"),
    ("H1", "A3", "B0"),
    ("H2", "A3", "A1"),
    ("H2", "A3", "A2"),
    ("H3", "C2", "C1"),
    ("H4", "D2", "D1"),
];

pub(crate) const PHASE1A_SPECS: [(&str, &str, &str); 27] = [
    ("H4-pareto", "D2_ANNEALED", "D1"),
    ("H4-pareto", "D2_ANNEALED", "D2"),
    ("N1", "A3", "B0"),
    ("N1", "A3", "RANDOM"),
    ("N1", "A3", "UNTRAINED"),
    ("N1", "A3", "NO_ENERGY"),
    ("N1", "A3", "ORACLE"),
    ("N1", "D2_ANNEALED", "RANDOM"),
    ("N1", "D2_ANNEALED", "ORACLE"),
    ("N1", "B0", "B0_UNTRAINED"),
    ("N1", "B0", "RANDOM_STEP"),
    ("N1", "S1_ANCHOR", "B0"),
    ("N1", "S2_EXCL", "B0"),
    ("N1", "S3_HINTS", "B0"),
    ("N1", "S12_ANCHOR_EXCL", "B0"),
    ("N1", "S13_ANCHOR_HINTS", "B0"),
    ("N1", "S23_EXCL_HINTS", "B0"),
    ("N1", "A3_MASKED", "UNTRAINED_MASKED"),
    ("N1", "A3_MASKED", "RANDOM_MASKED"),
    ("N1", "B0_MASKED", "UNTRAINED_MASKED"),
    ("N1", "B0_MASKED", "RANDOM_MASKED"),
    ("N1", "A3_MASKED", "CLUE_RANDOM"),
    ("N1", "B0_MASKED", "CLUE_RANDOM"),
    ("N1", "A3_MASKED", "B0_MASKED"),
    ("N1", "B0_MASKED", "B0"),
    ("N1", "A3_MASKED", "A3"),
    ("N2", "DENOISER_NO_ENERGY", "NO_ENERGY"),
];
