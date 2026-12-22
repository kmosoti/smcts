use crate::a2ui::BackjumpArc;
use crate::a2ui_build::{build_symbolic_strata, emit_step_frame, zendo_env_model};
use crate::config::{AblationConfig, BUDGET_LADDER, TargetAnchorMode, TaskKind};
use crate::core_loop::{
    find_or_alloc_query_cell, handle_refutation_at_step, is_cell_blocked, parse_rollout_directive,
    record_budget_timeout, sync_cell_lit,
};
use crate::features::{zendo_goal_anchor, zendo_snapshot_to_features};
use crate::live_emitter::LiveEmitter;
use crate::neural_eval::{
    NeuralBackend, NeuralCemPlanInput, NeuralPerfCounters, NeuralRunOptions,
    build_neural_latent_model, neural_cem_plan, push_cell_witness,
};
use crate::schemas::{zendo_action_schemas, zendo_fluent_specs};
use crate::telemetry::PilotRecord;
use crate::zendo_policy::select_zendo_step;
use smcts_bridge::{CegarPolicy, CellRegistry, ConformalSchedule};
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{CellId, FluentId, Lit, Stage};
use smcts_core::{Directive, Mode, Observation, SmctsCore};
use smcts_jepa::{DOMAIN_ZENDO, encode_zendo, pack_obs_input};
use smcts_verifier::{ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily};
use std::collections::BTreeMap;
use std::time::Instant;

#[allow(clippy::too_many_arguments)]
pub fn run_neural_zendo(
    backend: &NeuralBackend<'_>,
    ensemble: &[NeuralBackend<'_>],
    family: ZendoRuleFamily,
    config: AblationConfig,
    opts: NeuralRunOptions,
    max_budget: u32,
    seed: u64,
    perf: &mut NeuralPerfCounters,
    mut emitter: Option<&mut LiveEmitter>,
) -> Result<Vec<PilotRecord>, String> {
    let ckpt = backend.ckpt();
    let cfg_label = opts.config_label(config);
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
    let eff_q = ckpt.effective_linf_quantile();
    let sched = if opts.annealed {
        ConformalSchedule::budget_annealed(eff_q, 64, 0.50)
    } else if config.conformal_enabled() {
        ConformalSchedule::fixed(eff_q)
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
    let init_z = backend.encode_domain(
        &pack_obs_input(
            &encode_zendo(&zendo_snapshot_to_features(
                &env.snapshot(),
                &env.consistent_rules(),
            )),
            &[],
        ),
        DOMAIN_ZENDO,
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
    let mut last_encoded_stage: Option<Stage> = None;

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
            let z_neural = backend.encode_domain(
                &pack_obs_input(
                    &encode_zendo(&zendo_snapshot_to_features(&snap, &consistent)),
                    &[],
                ),
                DOMAIN_ZENDO,
                perf,
            )?;
            let z_cell = ckpt.project_to_cell(&z_neural);
            let goal_anchor = match opts.target_anchor {
                TargetAnchorMode::Subgoal => zendo_goal_anchor(&snap, &consistent),
                TargetAnchorMode::Current => z_cell,
            };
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
                    ensemble,
                    domain_id: DOMAIN_ZENDO,
                    z_curr: &z_neural,
                    mu_prior: &mu_prior,
                    goal_anchor: Some(&goal_anchor),
                    exclusions: &rctx.exclusions,
                    cfg: config,
                    conformal_r: margin,
                    annealed: opts.annealed,
                    control_mode: opts.control_mode,
                    hint_action: rctx.hint_action.map(|a| a.0 as usize),
                    denoiser_weight: opts.denoiser_weight,
                    disagreement_threshold: opts.disagreement_threshold,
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
            let (aids, ok_step, solved, viol_step) = select_zendo_step(
                &mut env,
                &all_rules,
                &consistent,
                &cem_res.actions,
                opts.control_mode.allow_oracle_fallback(),
                cell_blocked,
                &mut verifier_calls,
            );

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
            let need_frame = last_encoded_stage.is_none_or(|prev| st.0 > prev.0);
            if need_frame {
                last_encoded_stage = Some(st);
            }
            let next_dir = core
                .step(Observation::CandidateProposed {
                    actions: aids.clone(),
                    cells: vec![q_cell.id],
                    segment_fluents: if need_frame {
                        fluents.clone()
                    } else {
                        Vec::new()
                    },
                    segment_actions: if need_frame {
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
            } else {
                failed_attempts += if cell_blocked { 4 } else { 1 };
                push_cell_witness(&mut witnesses, q_cell.id, cem_res.best_cell, false);
                let cell_wits = witnesses.get(&q_cell.id).map_or(&[][..], Vec::as_slice);
                let (mid, cut) = handle_refutation_at_step(
                    &mut core,
                    &mut registry,
                    config,
                    &q_cell,
                    st,
                    &aids,
                    viol_step,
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
                    format!("neural:{}/{family:?} {cfg_label}", backend.name()),
                    cfg_label,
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
        records.push(PilotRecord {
            env: "zendo".to_string(),
            task: TaskKind::Zendo(family).as_str().to_string(),
            config: cfg_label.to_string(),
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
