use super::{
    HypothesisVerdict, Koan, LabeledKoan, ZendoConfig, ZendoRule, ZendoSegmentCheck, ZendoSnapshot,
    ZendoViolation,
};
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

#[derive(Debug, Clone)]
pub struct ZendoEnv {
    config: ZendoConfig,
    ground_truth: ZendoRule,
    history: Vec<LabeledKoan>,
    active_hypothesis: Option<ZendoRule>,
    step_count: u16,
    solved: bool,
}

impl ZendoEnv {
    #[must_use]
    pub fn new(config: ZendoConfig) -> Self {
        let rules = ZendoRule::rules_for_family(config.family);
        let mut rng = ChaCha8Rng::seed_from_u64(config.seed ^ 0x2E4D_0000_CAFE);
        let idx = (rng.next_u64() as usize) % rules.len();
        let ground_truth = rules[idx];
        let initial_koan = ground_truth.canonical_positive_example();
        let history = vec![LabeledKoan {
            koan: initial_koan,
            follows_rule: true,
        }];
        Self {
            config,
            ground_truth,
            history,
            active_hypothesis: None,
            step_count: 0,
            solved: false,
        }
    }

    #[must_use]
    pub const fn ground_truth(&self) -> ZendoRule {
        self.ground_truth
    }

    #[must_use]
    pub fn consistent_rules(&self) -> Vec<ZendoRule> {
        ZendoRule::all_rules()
            .into_iter()
            .filter(|rule| {
                self.history
                    .iter()
                    .all(|entry| rule.matches(&entry.koan) == entry.follows_rule)
            })
            .collect()
    }

    pub fn test_koan(&mut self, koan: Koan) -> Result<bool, ZendoViolation> {
        if !koan.is_valid() {
            return Err(ZendoViolation::InvalidKoanLength {
                len: koan.pieces.len(),
            });
        }
        if self.step_count >= self.config.max_steps {
            return Err(ZendoViolation::StepLimitReached);
        }
        self.step_count = self.step_count.saturating_add(1);
        let follows = self.ground_truth.matches(&koan);
        self.history.push(LabeledKoan {
            koan,
            follows_rule: follows,
        });
        Ok(follows)
    }

    pub fn submit_hypothesis(&mut self, hypothesis: ZendoRule) -> HypothesisVerdict {
        self.active_hypothesis = Some(hypothesis);
        self.step_count = self.step_count.saturating_add(1);

        let mut bad_indices = Vec::new();
        for (idx, entry) in self.history.iter().enumerate() {
            if hypothesis.matches(&entry.koan) != entry.follows_rule {
                bad_indices.push(idx);
            }
        }
        if !bad_indices.is_empty() {
            let first_bad = &self.history[bad_indices[0]];
            let predicted = hypothesis.matches(&first_bad.koan);
            return HypothesisVerdict::Refuted {
                counterexample: first_bad.koan.clone(),
                expected: first_bad.follows_rule,
                predicted,
                violations: vec![ZendoViolation::ContradictsHistory {
                    koan_indices: bad_indices,
                }],
            };
        }

        if let Some(ce) = ZendoRule::minimal_counterexample(self.ground_truth, hypothesis) {
            if self.config.hide_counterexamples {
                let placeholder = self
                    .history
                    .first()
                    .map(|e| e.koan.clone())
                    .unwrap_or_else(|| Koan { pieces: Vec::new() });
                return HypothesisVerdict::Refuted {
                    counterexample: placeholder,
                    expected: true,
                    predicted: false,
                    violations: vec![ZendoViolation::HiddenCounterexample],
                };
            }
            let expected = self.ground_truth.matches(&ce);
            let predicted = hypothesis.matches(&ce);
            self.history.push(LabeledKoan {
                koan: ce.clone(),
                follows_rule: expected,
            });
            HypothesisVerdict::Refuted {
                counterexample: ce.clone(),
                expected,
                predicted,
                violations: vec![ZendoViolation::CounterexampleWitness {
                    counterexample: ce,
                    expected,
                    predicted,
                }],
            }
        } else {
            self.solved = true;
            HypothesisVerdict::Accepted
        }
    }

    #[must_use]
    pub fn verify_segment(
        &self,
        proposed_hypothesis: Option<ZendoRule>,
        koans: &[Koan],
    ) -> ZendoSegmentCheck {
        let mut violations = Vec::new();
        for k in koans {
            if !k.is_valid() {
                violations.push(ZendoViolation::InvalidKoanLength {
                    len: k.pieces.len(),
                });
            }
        }
        if let Some(h) = proposed_hypothesis {
            let bad_indices: Vec<usize> = self
                .history
                .iter()
                .enumerate()
                .filter_map(|(idx, entry)| {
                    if h.matches(&entry.koan) != entry.follows_rule {
                        Some(idx)
                    } else {
                        None
                    }
                })
                .collect();
            if !bad_indices.is_empty() {
                violations.push(ZendoViolation::ContradictsHistory {
                    koan_indices: bad_indices,
                });
            }
            if let Some(ce) = ZendoRule::minimal_counterexample(self.ground_truth, h) {
                let expected = self.ground_truth.matches(&ce);
                let predicted = h.matches(&ce);
                violations.push(ZendoViolation::CounterexampleWitness {
                    counterexample: ce,
                    expected,
                    predicted,
                });
            }
        }
        ZendoSegmentCheck {
            ok: violations.is_empty(),
            violations,
            snapshot: self.snapshot(),
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> ZendoSnapshot {
        let positive_count = self.history.iter().filter(|k| k.follows_rule).count();
        let negative_count = self.history.len().saturating_sub(positive_count);
        ZendoSnapshot {
            seed: self.config.seed,
            family: self.config.family,
            step: self.step_count,
            max_steps: self.config.max_steps,
            solved: self.solved,
            history: self.history.clone(),
            active_hypothesis: self.active_hypothesis,
            consistent_rule_count: self.consistent_rules().len(),
            positive_count,
            negative_count,
        }
    }
}
