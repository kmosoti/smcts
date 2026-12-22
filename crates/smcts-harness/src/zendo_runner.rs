use crate::config::{AblationConfig, BUDGET_LADDER};
use crate::core_loop::{
    find_or_alloc_query_cell, handle_refutation, is_cell_blocked, push_residual,
    record_budget_timeout, sync_cell_lit,
};
use crate::features::{
    active_exclusions_from_core, calibrate_conformal, zendo_goal_anchor, zendo_snapshot_to_features,
};
use crate::schemas::{zendo_action_schemas, zendo_fluent_specs};
use crate::telemetry::PilotRecord;
use smcts_bridge::CellRegistry;
use smcts_core::SmctsCore;
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{ActionId, FluentId, Lit, Stage};
use smcts_core::{Directive, Mode, Observation};
use smcts_jepa::{CemConfig, CemPlanner, EpsilonLevel, encode_zendo};
use smcts_verifier::{HypothesisVerdict, Koan, ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily};
use std::time::Instant;

fn pick_splitting_koan(consistent: &[ZendoRule]) -> Option<Koan> {
    if consistent.len() <= 1 {
        return None;
    }
    let sample_n = consistent.len().min(5);
    let mut best: Option<(usize, Koan)> = None;
    for i in 0..sample_n {
        for j in (i + 1)..sample_n {
            if let Some(koan) = ZendoRule::minimal_counterexample(consistent[i], consistent[j]) {
                let pos = consistent.iter().filter(|r| r.matches(&koan)).count();
                let neg = consistent.len().saturating_sub(pos);
                let score = pos.min(neg);
                if best.as_ref().is_none_or(|(bs, _)| score > *bs) {
                    best = Some((score, koan));
                }
            }
        }
    }
    best.map(|(_, k)| k)
}

enum ZendoProposal {
    TestKoan(Koan),
    SubmitRule(ZendoRule),
}

pub fn run_zendo_ladder(
    family: ZendoRuleFamily,
    config: AblationConfig,
    epsilon: EpsilonLevel,
    max_budget: u32,
    seed: u64,
) -> Result<Vec<PilotRecord>, String> {
    let ladder: Vec<u32> = BUDGET_LADDER
        .iter()
        .copied()
        .filter(|&b| b <= max_budget)
        .collect();
    let ladder = if ladder.is_empty() {
        vec![max_budget]
    } else {
        ladder
    };

    let all_rules = ZendoRule::all_rules();
    let mut env = ZendoEnv::new(ZendoConfig {
        seed,
        family,
        max_steps: 64,
    });
    let mut core = SmctsCore::new(config.core_config(ladder[0]));
    let mut registry = CellRegistry::new();
    let mut residuals: Vec<f32> = vec![0.02, 0.04, 0.06, 0.09];
    let mut symbolic_ns = 0u64;
    let mut predictor_evals = 0usize;
    let mut verifier_calls = 0usize;
    let mut ood_events = 0usize;

    let goal_var = core.register_atom(AtomKind::Fluent(Stage(0), FluentId(0)));
    let _ = core.set_goal(vec![Lit::pos(goal_var)]);

    let fluents = zendo_fluent_specs();
    let schemas = zendo_action_schemas();

    let init_cons = env.consistent_rules();
    let mu_prior = encode_zendo(&zendo_snapshot_to_features(&env.snapshot(), &init_cons));
    let mut records = Vec::with_capacity(ladder.len());
    let mut total_iters = 0u32;
    let mut failed_attempts = 0u32;
    let mut prev_clamped = 0usize;
    let mut need_reground = false;

    for (rung_idx, &rung_budget) in ladder.iter().enumerate() {
        if rung_idx > 0 {
            let t0 = Instant::now();
            core.escalate_budget(rung_budget);
            symbolic_ns += t0.elapsed().as_nanos() as u64;
        }
        let rung_step_cap = (rung_budget / 4).min(64);

        while !env.snapshot().solved
            && (u32::from(env.snapshot().step) + failed_attempts) < rung_step_cap
            && !matches!(core.mode(), Mode::Halt(_))
        {
            total_iters += 1;
            let snap = env.snapshot();
            let consistent = env.consistent_rules();
            let z_curr = encode_zendo(&zendo_snapshot_to_features(&snap, &consistent));
            let anchor = zendo_goal_anchor(&snap, &consistent);

            let t_sym = Instant::now();
            let directive = core.poll_directive();
            let margin = calibrate_conformal(&residuals, 2, config.conformal_enabled());
            let mut exclusions = active_exclusions_from_core(&core, &registry, margin);
            if exclusions.len() > 6 {
                let start = exclusions.len() - 6;
                exclusions.drain(0..start);
            }
            let (q_cell, _) = find_or_alloc_query_cell(&mut core, &mut registry, &z_curr, true);
            symbolic_ns += t_sym.elapsed().as_nanos() as u64;

            let _clamped_count = match &directive {
                Directive::RequestRollout { clamped_lits, .. } => clamped_lits.len(),
                Directive::Done(_) => break,
                _ => 0,
            };

            let cem_cfg = CemConfig {
                samples: 8,
                horizon: 2,
                iterations: 3,
                elite_frac: 0.25,
                init_std: 0.42,
                r_ood: 3.0,
                goal_weight: 0.8,
                goal_bandwidth: 0.6,
                reward_weight: 0.15,
                action_count: all_rules.len().max(1),
            };
            let cem = CemPlanner::new(cem_cfg, config.energy_config(margin));
            let cem_seed = seed
                .wrapping_mul(0x517c_c1b7)
                .wrapping_add(u64::from(total_iters));
            let cem_out = cem.optimize(
                &z_curr,
                &mu_prior,
                Some(&anchor),
                &exclusions,
                epsilon,
                cem_seed,
            );
            predictor_evals += cem_out.predictor_step_evals;
            ood_events += cem_out.ood_events;

            let has_stale_budget = core
                .neg_cache()
                .iter()
                .any(|(_, c)| !c.exactness.is_proved());
            if need_reground || has_stale_budget {
                let re_out = cem.optimize(
                    &z_curr,
                    &mu_prior,
                    Some(&anchor),
                    &exclusions,
                    epsilon,
                    cem_seed ^ 0x5A5A,
                );
                predictor_evals += re_out.predictor_step_evals;
                ood_events += re_out.ood_events;
            }
            need_reground = false;

            let cell_blocked = is_cell_blocked(config, &exclusions, &z_curr);
            let cem_idx = cem_out
                .candidates
                .first()
                .and_then(|c| c.actions.first().copied())
                .unwrap_or(0);

            let proposal = if !config.r_plus_clamping() || cell_blocked {
                ZendoProposal::SubmitRule(all_rules[cem_idx % all_rules.len()])
            } else if consistent.len() == 1 {
                ZendoProposal::SubmitRule(consistent[0])
            } else if cem_out.false_affordances_seen > 0 && (total_iters % 2 == 1) {
                ZendoProposal::SubmitRule(consistent[cem_idx % consistent.len()])
            } else if let Some(koan) = pick_splitting_koan(&consistent) {
                ZendoProposal::TestKoan(koan)
            } else {
                ZendoProposal::SubmitRule(consistent.first().copied().unwrap_or(all_rules[0]))
            };

            let st = core.stage();
            let t_sym2 = Instant::now();
            let hist_var = core.register_atom(AtomKind::Fluent(st, FluentId(1)));
            let action_ids = match &proposal {
                ZendoProposal::TestKoan(_) => vec![ActionId(0), ActionId(1)],
                ZendoProposal::SubmitRule(_) => vec![ActionId(0), ActionId(1), ActionId(0)],
            };
            for (idx, &aid) in action_ids.iter().enumerate() {
                core.register_atom(AtomKind::Action(Stage(st.0 + idx as u16), aid));
            }
            let _ = sync_cell_lit(&mut core, q_cell.id);
            let pkey = PhaseKey::from_bytes(
                &[snap.step as u8, consistent.len() as u8],
                &[family as u8],
                &[epsilon.basis_points() as u8],
            );
            let seg_fluents = if total_iters == 1 {
                fluents.clone()
            } else {
                Vec::new()
            };
            let seg_actions = if total_iters == 1 {
                schemas.clone()
            } else {
                Vec::new()
            };
            let next_dir = core
                .step(Observation::CandidateProposed {
                    actions: action_ids.clone(),
                    cells: vec![q_cell.id],
                    segment_fluents: seg_fluents,
                    segment_actions: seg_actions,
                    goal_lits: vec![Lit::pos(goal_var)],
                    phase_key: pkey,
                })
                .map_err(|e| format!("zendo propose error: {e}"))?;
            symbolic_ns += t_sym2.elapsed().as_nanos() as u64;

            if !matches!(next_dir, Directive::RequestVerify { .. }) {
                if matches!(next_dir, Directive::Done(_)) {
                    break;
                }
                failed_attempts += 2;
                continue;
            }

            verifier_calls += 1;
            let (verified_ok, solved_now) = match proposal {
                ZendoProposal::TestKoan(koan) => {
                    let seg = env.verify_segment(None, std::slice::from_ref(&koan));
                    if seg.ok && !cell_blocked {
                        let _ = env.test_koan(koan);
                        (true, false)
                    } else {
                        (false, false)
                    }
                }
                ZendoProposal::SubmitRule(rule) => {
                    let seg = env.verify_segment(Some(rule), &[]);
                    let z_after =
                        encode_zendo(&zendo_snapshot_to_features(&seg.snapshot, &consistent));
                    if let Some(cand) = cem_out.candidates.first() {
                        push_residual(&mut residuals, &cand.terminal_z, &z_after);
                    }
                    if cell_blocked {
                        (false, false)
                    } else {
                        match env.submit_hypothesis(rule) {
                            HypothesisVerdict::Accepted => (true, true),
                            HypothesisVerdict::Refuted { .. } => (false, false),
                        }
                    }
                }
            };

            if verified_ok {
                let next_st = Stage(st.0.saturating_add(action_ids.len() as u16));
                let committed = if solved_now {
                    vec![Lit::pos(hist_var), Lit::pos(goal_var)]
                } else {
                    vec![Lit::pos(hist_var)]
                };
                let t_v = Instant::now();
                let _ = core
                    .step(Observation::Verified {
                        goal_reached: solved_now,
                        committed_lits: committed,
                        next_stage: next_st,
                    })
                    .map_err(|e| format!("zendo verified error: {e}"))?;
                symbolic_ns += t_v.elapsed().as_nanos() as u64;
            } else {
                failed_attempts += if cell_blocked { 4 } else { 1 };
                let post_snap = env.snapshot();
                let post_cons = env.consistent_rules();
                let z_good = encode_zendo(&zendo_snapshot_to_features(&post_snap, &post_cons));
                let mut z_bad = z_curr;
                z_bad[22] = (z_bad[22] + 0.35).clamp(0.0, 1.0);
                handle_refutation(
                    &mut core,
                    &mut registry,
                    config,
                    &q_cell,
                    st,
                    &action_ids,
                    &z_good,
                    &z_bad,
                    &mut prev_clamped,
                    &mut need_reground,
                    &mut symbolic_ns,
                )?;
            }
        }

        if !env.snapshot().solved {
            record_budget_timeout(
                &mut core,
                &mut registry,
                config,
                rung_budget,
                &mut symbolic_ns,
            );
        }

        let snap = env.snapshot();
        records.push(PilotRecord {
            env: "zendo".to_string(),
            task: format!("{family:?}"),
            config: config.as_str().to_string(),
            epsilon: epsilon.as_f64(),
            budget: rung_budget,
            seed,
            solved: snap.solved,
            steps: u32::from(snap.step),
            predictor_step_evals: predictor_evals,
            verifier_calls,
            symbolic_cpu_ns: symbolic_ns,
            ood_events,
            cegar_splits: core.stats().cegar_splits,
            core_clauses: core.neg_core().len(),
            cache_evictions: core.neg_cache().eviction_count(),
        });
    }

    Ok(records)
}
