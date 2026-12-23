//! Aggregate probe records and evaluate the preregistered gates G2 to G5.

use super::probe::ProbeRecord;
use super::search::{Arm, Counters, Ending};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Budgets at which the anytime curve is reported.
pub const LADDER: [u32; 5] = [16, 64, 256, 1024, 4096];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArmSummary {
    pub tasks: usize,
    pub solved: usize,
    /// `(budget, solved within that budget)`.
    pub curve: Vec<(u32, usize)>,
    pub solved_with_one_lemma: usize,
    /// Solved with fewer cited assertions than the library's proof.
    pub shorter_than_library: usize,
    pub exhausted: usize,
    pub counters: Counters,
    /// Share of calls from a live state that produced a refuted state.
    pub engagement: f64,
    pub wasted_share: f64,
    /// `(library proof length bucket, solved, tasks)`.
    pub by_library_steps: Vec<(String, usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paired {
    pub treatment: Arm,
    pub baseline: Arm,
    pub wins: usize,
    pub losses: usize,
    pub delta: f64,
    pub mcnemar_exact_p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gate {
    pub name: String,
    pub value: f64,
    pub verdict: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProbeSummary {
    pub budget: u32,
    pub rejected_by_kernel: usize,
    pub arms: BTreeMap<String, ArmSummary>,
    pub paired: Vec<Paired>,
    pub gates: Vec<Gate>,
}

fn bucket(steps: usize) -> usize {
    [2, 4, 8, 16, 32]
        .iter()
        .position(|&b| steps <= b)
        .unwrap_or(5)
}

const BUCKETS: [&str; 6] = ["1-2", "3-4", "5-8", "9-16", "17-32", "33+"];

fn ratio(a: f64, b: f64) -> f64 {
    if b == 0.0 { 0.0 } else { a / b }
}

/// Two-sided exact sign test on discordant pairs.
#[must_use]
pub fn mcnemar_exact(wins: usize, losses: usize) -> f64 {
    let n = wins + losses;
    let ln_half_n = -(n as f64) * std::f64::consts::LN_2;
    let (mut ln_choose, mut tail) = (0.0f64, 0.0f64);
    for k in 0..=wins.min(losses) {
        if k > 0 {
            ln_choose += ((n + 1 - k) as f64 / k as f64).ln();
        }
        tail += (ln_choose + ln_half_n).exp();
    }
    (2.0 * tail).min(1.0)
}

fn summarize_arm(recs: &[&ProbeRecord], budget: u32) -> ArmSummary {
    let solved: Vec<_> = recs.iter().filter(|r| r.kernel_accepted).collect();
    let mut total = Counters::default();
    let mut by = [(0usize, 0usize); 6];
    for r in recs {
        let c = &r.counters;
        total.calls += c.calls;
        total.from_live += c.from_live;
        total.live_to_refuted += c.live_to_refuted;
        total.wasted += c.wasted;
        total.unknown += c.unknown;
        let b = &mut by[bucket(r.library_steps)];
        b.0 += usize::from(r.kernel_accepted);
        b.1 += 1;
    }
    let within = |b: u32| solved.iter().filter(|r| r.counters.calls <= b).count();
    ArmSummary {
        tasks: recs.len(),
        solved: solved.len(),
        curve: LADDER
            .iter()
            .filter(|b| **b <= budget)
            .map(|&b| (b, within(b)))
            .collect(),
        solved_with_one_lemma: solved.iter().filter(|r| r.found_steps <= 1).count(),
        shorter_than_library: solved
            .iter()
            .filter(|r| r.found_steps < r.library_steps)
            .count(),
        exhausted: recs
            .iter()
            .filter(|r| r.ending == Ending::Exhausted)
            .count(),
        engagement: ratio(f64::from(total.live_to_refuted), f64::from(total.from_live)),
        wasted_share: ratio(f64::from(total.wasted), f64::from(total.calls)),
        by_library_steps: BUCKETS
            .iter()
            .zip(by)
            .map(|(name, (s, n))| ((*name).to_string(), s, n))
            .collect(),
        counters: total,
    }
}

fn paired(records: &[ProbeRecord], treatment: Arm, baseline: Arm) -> Option<Paired> {
    let solved = |arm: Arm| -> BTreeMap<&str, bool> {
        let of_arm = records.iter().filter(|r| r.arm == arm);
        of_arm
            .map(|r| (r.label.as_str(), r.kernel_accepted))
            .collect()
    };
    let (t, b) = (solved(treatment), solved(baseline));
    let pairs: Vec<(bool, bool)> = t
        .iter()
        .filter_map(|(k, &v)| Some((v, *b.get(k)?)))
        .collect();
    if pairs.is_empty() {
        return None;
    }
    let wins = pairs.iter().filter(|p| p.0 && !p.1).count();
    let losses = pairs.iter().filter(|p| !p.0 && p.1).count();
    Some(Paired {
        treatment,
        baseline,
        wins,
        losses,
        delta: (wins as f64 - losses as f64) / pairs.len() as f64,
        mcnemar_exact_p: mcnemar_exact(wins, losses),
    })
}

fn gate(name: &str, value: f64, verdict: &str) -> Gate {
    Gate {
        name: name.to_string(),
        value,
        verdict: verdict.to_string(),
    }
}

const fn pass(ok: bool) -> &'static str {
    if ok { "pass" } else { "fail" }
}

#[must_use]
pub fn summarize(records: &[ProbeRecord], budget: u32) -> ProbeSummary {
    let mut groups: BTreeMap<Arm, Vec<&ProbeRecord>> = BTreeMap::new();
    for r in records {
        groups.entry(r.arm).or_default().push(r);
    }
    let arms: BTreeMap<Arm, ArmSummary> = groups
        .iter()
        .map(|(&a, recs)| (a, summarize_arm(recs, budget)))
        .collect();
    let contrasts = [
        (Arm::FreqRefute, Arm::Freq),
        (Arm::SizeRefute, Arm::Size),
        (Arm::Freq, Arm::Size),
        (Arm::Size, Arm::Random),
    ];
    let paired: Vec<Paired> = contrasts
        .iter()
        .filter_map(|&(t, b)| paired(records, t, b))
        .collect();
    let mut gates = Vec::new();
    if let Some(r) = arms.get(&Arm::Random) {
        let verdict = pass(r.engagement >= 0.10);
        gates.push(gate("G2_engagement", r.engagement, verdict));
    }
    let rate = |n: usize, a: &ArmSummary| ratio(n as f64, a.tasks as f64);
    let best = arms.values().map(|a| rate(a.solved, a)).fold(0.0, f64::max);
    gates.push(gate(
        "G3_headroom",
        best,
        pass((0.10..=0.70).contains(&best)),
    ));
    let mut trivial: Vec<&str> = records
        .iter()
        .filter(|r| r.kernel_accepted && r.found_steps <= 1)
        .map(|r| r.label.as_str())
        .collect();
    trivial.sort_unstable();
    trivial.dedup();
    let tasks = arms.values().map(|a| a.tasks).max().unwrap_or(0);
    let trivial = ratio(trivial.len() as f64, tasks as f64);
    gates.push(gate("G4_not_trivial", trivial, pass(trivial <= 0.10)));
    if let Some(p) = paired.iter().find(|p| p.treatment == Arm::FreqRefute) {
        let verdict = match (p.mcnemar_exact_p < 0.05, p.delta > 0.0) {
            (true, true) => "supported",
            (true, false) => "falsified",
            _ => "inconclusive",
        };
        gates.push(gate("G5_refutation_value", p.delta, verdict));
    }
    ProbeSummary {
        budget,
        rejected_by_kernel: records
            .iter()
            .filter(|r| r.ending == Ending::Solved && !r.kernel_accepted)
            .count(),
        arms: arms
            .into_iter()
            .map(|(a, s)| (a.as_str().to_string(), s))
            .collect(),
        paired,
        gates,
    }
}
