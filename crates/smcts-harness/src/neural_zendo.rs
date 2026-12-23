use crate::a2ui::BackjumpArc;
use crate::config::{
    AblationConfig, BUDGET_LADDER, ControlMode, TargetAnchorMode, TaskKind, ZendoMaskMode,
    ZendoPlannerMode,
};
use crate::core_loop::{
    find_or_alloc_query_cell_with_radius, handle_refutation_at_step, is_cell_blocked,
    parse_rollout_directive, record_budget_timeout, sync_cell_lit,
};
use crate::features_rich::{encode_zendo_obs_for_dim, zendo_history_goal_rich_obs};
use crate::features_zendo::zendo_history_goal_anchor;
use crate::live_emitter::LiveEmitter;
use crate::neural_crafter_aux::{make_cegar_policy, make_conformal_schedule};
use crate::neural_diag::emit_zendo_step_frame;
use crate::neural_eval::{
    NeuralBackend, NeuralCemExtOpts, NeuralCemPlanInput, NeuralPerfCounters, NeuralRunOptions,
    neural_cem_plan_ext, push_cell_witness,
};
use crate::schemas::{zendo_action_schemas, zendo_fluent_specs};
use crate::telemetry::PilotRecord;
use crate::zendo_policy::{
    ZendoMove, build_zendo_mask, record_tried_zendo_move, select_zendo_step,
};
use smcts_bridge::CellRegistry;
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{CellId, FluentId, Lit, Stage};
use smcts_core::{Directive, Mode, Observation, SmctsCore};
use smcts_jepa::{DOMAIN_ZENDO, RICH_OBS_INPUT_DIM, pack_obs_input};
use smcts_verifier::{ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily};
use std::collections::{BTreeMap, BTreeSet};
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
    let mut env = ZendoEnv::new(ZendoConfig::hidden_ce(seed, family, 64));
    let mut core = SmctsCore::new(config.core_config(ladder[0]));
    let mut registry = CellRegistry::new();
    let mut witnesses: BTreeMap<CellId, Vec<([f32; 24], bool)>> = BTreeMap::new();
    let mut tried_moves: BTreeSet<usize> = BTreeSet::new();
    let sched = make_conformal_schedule(ckpt.effective_linf_quantile(), config, opts.annealed);
    let policy = make_cegar_policy(config);
    let (eff_anchor, eff_excl, eff_hints) = (
        opts.eff_use_anchor(config),
        opts.eff_use_exclusions(config),
        opts.eff_use_hints(config),
    );
    let need_consistent = opts.control_mode == ControlMode::Oracle
        || opts.zendo_mask == ZendoMaskMode::ClueConsistent;

    let goal_var = core.register_atom(AtomKind::Fluent(Stage(0), FluentId(0)));
    let _ = core.set_goal(vec![Lit::pos(goal_var)]);
    let fluents = zendo_fluent_specs();
    let schemas = zendo_action_schemas();
    let mu_prior = ckpt.domain_mu_prior_cell(DOMAIN_ZENDO);
    let cell_radius = if config.cegar_d_max() > 0 { 0.10 } else { 0.04 };
    let ext_opts = NeuralCemExtOpts {
        exact_enum: opts.zendo_planner == ZendoPlannerMode::Exact,
        value_weight: opts.value_weight,
        policy_weight: opts.policy_weight,
        feas_log_weight: opts.feas_log_weight,
    };

    let mut records = Vec::with_capacity(ladder.len());
    let (mut symbolic_ns, mut predictor_evals, mut verifier_calls, mut ood_events) =
        (0u64, 0usize, 0usize, 0usize);
    let (mut total_iters, mut failed_attempts) = (0u32, 0u32);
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
            let consistent = if need_consistent {
                env.consistent_rules()
            } else {
                Vec::new()
            };
            let obs_vec = encode_zendo_obs_for_dim(ckpt.arch.input_dim, &snap);
            let z_neural = backend.encode_slice(&obs_vec, DOMAIN_ZENDO, perf)?;
            let z_cell = ckpt.project_to_cell(&z_neural);
            let goal_anchor_opt = match opts.target_anchor {
                TargetAnchorMode::Subgoal | TargetAnchorMode::Terminal => {
                    let g_z = if ckpt.arch.input_dim == RICH_OBS_INPUT_DIM {
                        let rich = zendo_history_goal_rich_obs(&snap);
                        backend.encode_slice(&rich, DOMAIN_ZENDO, perf)?
                    } else {
                        let g_obs = pack_obs_input(&zendo_history_goal_anchor(&snap), &[]);
                        backend.encode_domain(&g_obs, DOMAIN_ZENDO, perf)?
                    };
                    Some(ckpt.project_to_cell(&g_z))
                }
                TargetAnchorMode::Current => Some(z_cell),
                TargetAnchorMode::None => None,
            };
            let margin = sched.radius_for_budget(rung_budget);
            let excl_margin = if eff_excl {
                (margin * 0.12).clamp(0.01, 0.05)
            } else {
                0.0
            };

            let t_sym = Instant::now();
            let Some(mut rctx) = parse_rollout_directive(
                &core,
                &registry,
                core.poll_directive(),
                excl_margin,
                pending_mid_lit,
            )?
            else {
                break;
            };
            if !eff_excl {
                rctx.exclusions.clear();
            }
            let (q_cell, _) = find_or_alloc_query_cell_with_radius(
                &mut core,
                &mut registry,
                &z_cell,
                false,
                cell_radius,
            );
            symbolic_ns += t_sym.elapsed().as_nanos() as u64;

            let mask_buf = build_zendo_mask(opts.zendo_mask, &tried_moves, &all_rules, &consistent);
            let hint_move = eff_hints
                .then(|| rctx.hint_action.map(ZendoMove::from_action_id))
                .flatten();
            let cem_seed = seed
                .wrapping_mul(0x517c_c1b7)
                .wrapping_add(u64::from(total_iters));
            let cem_res = neural_cem_plan_ext(
                &NeuralCemPlanInput {
                    backend,
                    ensemble,
                    domain_id: DOMAIN_ZENDO,
                    z_curr: &z_neural,
                    mu_prior: &mu_prior,
                    goal_anchor: if eff_anchor {
                        goal_anchor_opt.as_ref()
                    } else {
                        None
                    },
                    exclusions: &rctx.exclusions,
                    cfg: config,
                    conformal_r: excl_margin,
                    annealed: opts.annealed,
                    control_mode: opts.control_mode,
                    hint_action: hint_move,
                    allowed_actions: mask_buf.as_ref().map(|m| m.as_slice()),
                    denoiser_weight: opts.denoiser_weight,
                    disagreement_threshold: opts.disagreement_threshold,
                    potential_shaping: opts.potential_shaping,
                    budget: rung_budget,
                    horizon: 1,
                    seed: cem_seed,
                },
                &ext_opts,
                perf,
            )?;
            predictor_evals += cem_res.evals;
            ood_events += cem_res.ood_hits;
            pending_mid_lit = None;

            let cell_blocked =
                eff_excl && is_cell_blocked(config, &rctx.exclusions, &q_cell, &z_cell);
            let (aids, ok_step, solved, viol_step) = select_zendo_step(
                &mut env,
                &all_rules,
                &consistent,
                &cem_res.actions,
                opts.control_mode.allow_oracle_fallback(),
                cell_blocked,
                &mut verifier_calls,
            );
            record_tried_zendo_move(
                &mut tried_moves,
                &cem_res.actions,
                cell_blocked,
                opts.control_mode.allow_oracle_fallback(),
                solved,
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
                if cell_blocked {
                    failed_attempts += 1;
                }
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
                if cell_blocked {
                    failed_attempts += 1;
                }
                push_cell_witness(&mut witnesses, q_cell.id, z_cell, false);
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
                    &z_cell,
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
                emit_zendo_step_frame(
                    em,
                    backend.name(),
                    family,
                    cfg_label,
                    &cur_snap,
                    &core,
                    &registry,
                    last_cut.clone(),
                    &z_neural,
                    &z_cell,
                    &mu_prior,
                    &cem_res,
                    &rctx.exclusions,
                    config,
                    margin,
                    ood_events,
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
