use crate::a2ui::BackjumpArc;
use crate::a2ui_build::{build_symbolic_strata, emit_step_frame, zendo_env_model};
use crate::config::{AblationConfig, BUDGET_LADDER, TaskKind};
use crate::core_loop::{
    find_or_alloc_query_cell, handle_refutation_with_policy, is_cell_blocked,
    parse_rollout_directive, record_budget_timeout, sync_cell_lit,
};
use crate::features::zendo_snapshot_to_features;
use crate::live_emitter::LiveEmitter;
use crate::neural_eval::{
    NeuralBackend, NeuralCemPlanInput, NeuralPerfCounters, build_neural_latent_model,
    neural_cem_plan, point_in_exclusions, push_cell_witness,
};
use crate::schemas::{pick_splitting_koan, zendo_action_schemas, zendo_fluent_specs};
use crate::telemetry::PilotRecord;
use smcts_bridge::{CegarPolicy, CellRegistry, ConformalSchedule};
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{ActionId, CellId, FluentId, Lit, Stage};
use smcts_core::{Directive, Mode, Observation, SmctsCore};
use smcts_jepa::{encode_zendo, pack_obs_input};
use smcts_verifier::{HypothesisVerdict, ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily};
use std::collections::BTreeMap;
use std::time::Instant;

#[allow(clippy::too_many_arguments)]
pub fn run_neural_zendo(
    backend: &NeuralBackend<'_>,
    family: ZendoRuleFamily,
    config: AblationConfig,
    annealed: bool,
    max_budget: u32,
    seed: u64,
    perf: &mut NeuralPerfCounters,
    mut emitter: Option<&mut LiveEmitter>,
) -> Result<Vec<PilotRecord>, String> {
    let ckpt = backend.ckpt();
    let ladder: Vec<u32> = BUDGET_LADDER
        .iter()
        .copied()
        .filter(|&b| b <= max_budget)
        .collect();
    let all_rules = ZendoRule::all_rules();
    let mut env = ZendoEnv::new(ZendoConfig {
        seed,
        family,
        max_steps: 64,
    });
    let mut core = SmctsCore::new(config.core_config(ladder[0]));
    let mut registry = CellRegistry::new();
    let mut witnesses: BTreeMap<CellId, Vec<([f32; 24], bool)>> = BTreeMap::new();
    let sched = if annealed {
        ConformalSchedule::budget_annealed(ckpt.d_cal_quantile, 64, 0.50)
    } else if config.conformal_enabled() {
        ConformalSchedule::fixed(ckpt.d_cal_quantile)
    } else {
        ConformalSchedule::fixed(0.0)
    };
    let policy = if config.cegar_d_max() > 0 {
        CegarPolicy::phase1_hysteresis()
    } else {
        CegarPolicy::eager()
    };

    let goal_var = core.register_atom(AtomKind::Fluent(Stage(0), FluentId(0)));
    let _ = core.set_goal(vec![Lit::pos(goal_var)]);
    let fluents = zendo_fluent_specs();
    let schemas = zendo_action_schemas();
    let init_z = backend.encode(
        &pack_obs_input(
            &encode_zendo(&zendo_snapshot_to_features(
                &env.snapshot(),
                &env.consistent_rules(),
            )),
            &[],
        ),
        perf,
    )?;
    let mu_prior = ckpt.project_to_cell(&init_z);

    let mut records = Vec::with_capacity(ladder.len());
    let mut symbolic_ns = 0u64;
    let mut predictor_evals = 0usize;
    let mut verifier_calls = 0usize;
    let mut ood_events = 0usize;
    let mut total_iters = 0u32;
    let mut failed_attempts = 0u32;
    let mut pending_mid_lit: Option<Lit> = None;
    let mut last_cut: Option<BackjumpArc> = None;
    let mut last_step_failed = false;

    for (rung_idx, &rung_budget) in ladder.iter().enumerate() {
        if rung_idx > 0 {
            let t0 = Instant::now();
            core.escalate_budget(rung_budget);
            symbolic_ns += t0.elapsed().as_nanos() as u64;
        }
        let rung_cap = (rung_budget / 4).min(64);
        while !env.snapshot().solved
            && (u32::from(env.snapshot().step) + failed_attempts) < rung_cap
            && !matches!(core.mode(), Mode::Halt(_))
        {
            total_iters += 1;
            let snap = env.snapshot();
            let consistent = env.consistent_rules();
            let z_neural = backend.encode(
                &pack_obs_input(
                    &encode_zendo(&zendo_snapshot_to_features(&snap, &consistent)),
                    &[],
                ),
                perf,
            )?;
            let z_cell = ckpt.project_to_cell(&z_neural);
            let margin = sched.radius_for_budget(rung_budget);

            let t_sym = Instant::now();
            let Some(rctx) = parse_rollout_directive(
                &core,
                &registry,
                core.poll_directive(),
                margin,
                pending_mid_lit,
            )?
            else {
                break;
            };
            let (q_cell, _) = find_or_alloc_query_cell(&mut core, &mut registry, &z_cell, true);
            symbolic_ns += t_sym.elapsed().as_nanos() as u64;

            let cem_seed = seed
                .wrapping_mul(0x517c_c1b7)
                .wrapping_add(u64::from(total_iters));
            let cem_res = neural_cem_plan(
                &NeuralCemPlanInput {
                    backend,
                    z_curr: &z_neural,
                    mu_prior: &mu_prior,
                    goal_anchor: Some(&z_cell),
                    exclusions: &rctx.exclusions,
                    cfg: config,
                    conformal_r: margin,
                    annealed,
                    warm_start: rctx.warm_start_hit,
                    stale_budget_clauses: rctx.stale_budget_clauses,
                    budget: rung_budget,
                    horizon: 2,
                    seed: cem_seed,
                },
                perf,
            )?;
            predictor_evals += cem_res.evals;
            ood_events += cem_res.ood_hits;
            pending_mid_lit = None;

            let cell_blocked = is_cell_blocked(config, &rctx.exclusions, &q_cell, &z_cell);
            let in_shell = point_in_exclusions(&rctx.exclusions, &z_cell);
            let submit_idx = cem_res.actions.first().copied().unwrap_or(0);
            let try_neural_guess = (!last_step_failed
                && !rctx.warm_start_hit
                && consistent.len() > 1
                && cem_res.best_feas >= 0.65)
                || (in_shell && !annealed && consistent.len() > 1);
            let (aids, ok_step, solved) =
                if !config.r_plus_clamping() || cell_blocked || try_neural_guess {
                    let rule = all_rules[submit_idx % all_rules.len()];
                    verifier_calls += 1;
                    let v = env.submit_hypothesis(rule);
                    (
                        vec![
                            ActionId(0),
                            ActionId(1),
                            ActionId(10 + (submit_idx % all_rules.len()) as u16),
                        ],
                        matches!(v, HypothesisVerdict::Accepted),
                        env.snapshot().solved,
                    )
                } else if consistent.len() == 1 {
                    verifier_calls += 1;
                    let v = env.submit_hypothesis(consistent[0]);
                    (
                        vec![ActionId(0), ActionId(1)],
                        matches!(v, HypothesisVerdict::Accepted),
                        env.snapshot().solved,
                    )
                } else if let Some(koan) = pick_splitting_koan(&consistent) {
                    verifier_calls += 1;
                    let ok = env.test_koan(koan).is_ok();
                    (vec![ActionId(0), ActionId(1)], ok, env.snapshot().solved)
                } else {
                    verifier_calls += 1;
                    let v = env.submit_hypothesis(consistent[0]);
                    (
                        vec![ActionId(0), ActionId(1)],
                        matches!(v, HypothesisVerdict::Accepted),
                        env.snapshot().solved,
                    )
                };

            let st = core.stage();
            let hv = core.register_atom(AtomKind::Fluent(st, FluentId(1)));
            for (i, &aid) in aids.iter().enumerate() {
                core.register_atom(AtomKind::Action(Stage(st.0 + i as u16), aid));
            }
            let _ = sync_cell_lit(&mut core, q_cell.id);
            let pkey = PhaseKey::from_bytes(
                &snap.step.to_le_bytes(),
                &[family as u8],
                &rung_budget.to_le_bytes(),
            );
            let next_dir = core
                .step(Observation::CandidateProposed {
                    actions: aids.clone(),
                    cells: vec![q_cell.id],
                    segment_fluents: if total_iters == 1 {
                        fluents.clone()
                    } else {
                        Vec::new()
                    },
                    segment_actions: if total_iters == 1 {
                        schemas.clone()
                    } else {
                        Vec::new()
                    },
                    goal_lits: vec![Lit::pos(goal_var)],
                    phase_key: pkey,
                })
                .map_err(|e| format!("neural zendo propose: {e}"))?;
            if !matches!(next_dir, Directive::RequestVerify { .. }) {
                if matches!(next_dir, Directive::Done(_)) {
                    break;
                }
                failed_attempts += 2;
                continue;
            }
            if ok_step {
                let next_st = Stage(st.0.saturating_add(aids.len() as u16));
                let committed = if solved {
                    vec![Lit::pos(hv), Lit::pos(goal_var)]
                } else {
                    vec![Lit::pos(hv)]
                };
                let _ = core.step(Observation::Verified {
                    goal_reached: solved,
                    committed_lits: committed,
                    next_stage: next_st,
                });
                push_cell_witness(&mut witnesses, q_cell.id, z_cell, true);
                last_step_failed = false;
            } else {
                failed_attempts += if cell_blocked { 4 } else { 1 };
                last_step_failed = true;
                push_cell_witness(&mut witnesses, q_cell.id, cem_res.best_cell, false);
                let cell_wits = witnesses.get(&q_cell.id).map_or(&[][..], Vec::as_slice);
                let (mid, cut) = handle_refutation_with_policy(
                    &mut core,
                    &mut registry,
                    config,
                    &q_cell,
                    st,
                    &aids,
                    &z_cell,
                    &cem_res.best_cell,
                    cell_blocked,
                    policy,
                    cell_wits,
                    rung_budget,
                    &mut symbolic_ns,
                )?;
                pending_mid_lit = mid;
                if cut.is_some() {
                    last_cut = cut;
                }
            }

            if let Some(em) = emitter.as_deref_mut()
                && total_iters % 4 == 1
            {
                let cur_snap = env.snapshot();
                let cfg_tag = if annealed {
                    "D2_ANNEALED"
                } else {
                    config.as_str()
                };
                let cl = build_neural_latent_model(
                    &z_neural,
                    &z_cell,
                    &mu_prior,
                    &cem_res,
                    &rctx.exclusions,
                    config,
                    margin,
                    ood_events,
                );
                emit_step_frame(
                    Some(em),
                    0,
                    "neural_zendo_step",
                    "ZendoBoard",
                    zendo_env_model(&cur_snap),
                    build_symbolic_strata(&core, &registry, last_cut.clone()),
                    cl,
                    format!("neural:{}/{family:?} {cfg_tag}", backend.name()),
                    cfg_tag,
                    0.0,
                    cur_snap.solved,
                    serde_json::json!({"step": cur_snap.step, "backend": backend.name()}),
                );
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
        let cfg_name = if annealed {
            "D2_ANNEALED".to_string()
        } else {
            config.as_str().to_string()
        };
        records.push(PilotRecord {
            env: "zendo".to_string(),
            task: TaskKind::Zendo(family).as_str().to_string(),
            config: cfg_name,
            epsilon: 0.0,
            budget: rung_budget,
            seed,
            solved: env.snapshot().solved,
            steps: u32::from(env.snapshot().step),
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
