use crate::a2ui::BackjumpArc;
use crate::a2ui_build::{build_symbolic_strata, crafter_env_model, emit_step_frame};
use crate::config::{AblationConfig, BUDGET_LADDER, TargetAnchorMode, TaskKind};
use crate::core_loop::{
    find_or_alloc_query_cell, handle_refutation_at_step, is_cell_blocked, parse_rollout_directive,
    record_budget_timeout, sync_cell_lit,
};
use crate::crafter_plan::{
    guided_segment, is_benign_facing_turn, is_concrete_violation, next_subgoal,
};
use crate::features::{crafter_goal_anchor, crafter_snapshot_to_features};
use crate::live_emitter::LiveEmitter;
use crate::neural_eval::{
    NeuralBackend, NeuralCemPlanInput, NeuralPerfCounters, NeuralRunOptions,
    build_neural_latent_model, neural_cem_plan, push_cell_witness,
};
use crate::schemas::{
    crafter_action_schemas, crafter_fluent_specs, subgoal_fluent_id, task_goal_fluent,
};
use crate::telemetry::PilotRecord;
use smcts_bridge::{CegarPolicy, CellRegistry, ConformalSchedule};
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{ActionId, CellId, Lit, Stage};
use smcts_core::{Directive, Mode, Observation, SmctsCore};
use smcts_jepa::{DOMAIN_CRAFTER, encode_crafter, pack_obs_input};
use smcts_verifier::{CrafterAction, CrafterConfig, CrafterEnv, CrafterTask};
use std::collections::BTreeMap;
use std::time::Instant;

#[allow(clippy::too_many_arguments)]
pub fn run_neural_crafter(
    backend: &NeuralBackend<'_>,
    ensemble: &[NeuralBackend<'_>],
    task: CrafterTask,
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
    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(256));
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

    let goal_var = core.register_atom(AtomKind::Fluent(Stage(0), task_goal_fluent(task)));
    let _ = core.set_goal(vec![Lit::pos(goal_var)]);
    let fluents = crafter_fluent_specs();
    let schemas = crafter_action_schemas();
    let init_snap = env.snapshot();
    let init_patch: Vec<u8> = init_snap.local_patch.iter().map(|t| *t as u8).collect();
    let init_z = backend.encode_domain(
        &pack_obs_input(
            &encode_crafter(&crafter_snapshot_to_features(&init_snap)),
            &init_patch,
        ),
        DOMAIN_CRAFTER,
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
        let rung_cap = (rung_budget * 3) / 4;
        while !env.is_task_solved()
            && env.snapshot().alive
            && (u32::from(env.snapshot().step) + failed_attempts) < rung_cap
            && !matches!(core.mode(), Mode::Halt(_))
        {
            total_iters += 1;
            let snap = env.snapshot();
            let patch: Vec<u8> = snap.local_patch.iter().map(|t| *t as u8).collect();
            let obs_f = encode_crafter(&crafter_snapshot_to_features(&snap));
            let z_neural =
                backend.encode_domain(&pack_obs_input(&obs_f, &patch), DOMAIN_CRAFTER, perf)?;
            let z_cell = ckpt.project_to_cell(&z_neural);
            let subgoal = next_subgoal(&snap);
            let goal_anchor = match opts.target_anchor {
                TargetAnchorMode::Subgoal => crafter_goal_anchor(&snap),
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
                .wrapping_mul(0x9e37_79b9)
                .wrapping_add(u64::from(total_iters));
            let cem_res = neural_cem_plan(
                &NeuralCemPlanInput {
                    backend,
                    ensemble,
                    domain_id: DOMAIN_CRAFTER,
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
                    horizon: 3,
                    seed: cem_seed,
                },
                perf,
            )?;
            predictor_evals += cem_res.evals;
            ood_events += cem_res.ood_hits;
            pending_mid_lit = None;

            let cem_acts: Vec<CrafterAction> = cem_res
                .actions
                .iter()
                .filter_map(|&idx| CrafterAction::from_index(idx as u8))
                .collect();
            let cell_blocked = is_cell_blocked(config, &rctx.exclusions, &q_cell, &z_cell);
            // Zero solver oracle leakage in neural/random/untrained/no-energy modes!
            // Only the explicit `ORACLE` upper-bound control may call `guided_segment`.
            let candidate = if opts.control_mode.allow_oracle_fallback() {
                let g = guided_segment(&env, subgoal);
                if g.is_empty() { cem_acts } else { g }
            } else if cell_blocked || cem_acts.is_empty() {
                vec![CrafterAction::Noop]
            } else if cem_res.disagreement_stop {
                vec![cem_acts[0]]
            } else {
                cem_acts
            };
            if candidate.is_empty() {
                failed_attempts += 4;
                continue;
            }

            let st = core.stage();
            let sg_var = core.register_atom(AtomKind::Fluent(st, subgoal_fluent_id(subgoal)));
            let mut aids = Vec::with_capacity(candidate.len());
            for (idx, &a) in candidate.iter().enumerate() {
                let aid = ActionId(a.as_index() as u16);
                core.register_atom(AtomKind::Action(
                    Stage(st.0.saturating_add(idx as u16)),
                    aid,
                ));
                aids.push(aid);
            }
            let _ = sync_cell_lit(&mut core, q_cell.id);
            let pkey = PhaseKey::from_bytes(
                &[snap.player_x, snap.player_y, snap.inventory.wood],
                &[task as u8, subgoal_fluent_id(subgoal).0 as u8],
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
                .map_err(|e| format!("neural crafter propose: {e}"))?;
            if !matches!(next_dir, Directive::RequestVerify { .. }) {
                if matches!(next_dir, Directive::Done(_)) {
                    break;
                }
                failed_attempts += 4;
                continue;
            }

            verifier_calls += 1;
            let check = env.verify_segment(&candidate);
            let hard_fail = !check.ok && !is_benign_facing_turn(&candidate, &check.violations);
            if !hard_fail && !cell_blocked {
                for &act in &candidate {
                    let _ = env.step(act);
                    if env.is_task_solved() || !env.snapshot().alive {
                        break;
                    }
                }
                let solved = env.is_task_solved();
                let next_st = Stage(st.0.saturating_add(candidate.len().max(1) as u16));
                let committed = if solved {
                    vec![Lit::pos(sg_var), Lit::pos(goal_var)]
                } else {
                    vec![Lit::pos(sg_var)]
                };
                let _ = core.step(Observation::Verified {
                    goal_reached: solved,
                    committed_lits: committed,
                    next_stage: next_st,
                });
                push_cell_witness(&mut witnesses, q_cell.id, z_cell, true);
            } else {
                failed_attempts += if cell_blocked { 8 } else { 2 };
                push_cell_witness(&mut witnesses, q_cell.id, cem_res.best_cell, false);
                let viol_step = check.violations.first().map(|v| v.step_index);
                let spurious = !is_concrete_violation(&check.violations) || cell_blocked;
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
                    spurious,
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
                && total_iters % 6 == 1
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
                    "neural_crafter_step",
                    "Grid2D",
                    crafter_env_model(&env, &cur_snap),
                    build_symbolic_strata(&core, &registry, last_cut.clone()),
                    cl,
                    format!("neural:{}/{task:?} {cfg_label}", backend.name()),
                    cfg_label,
                    0.0,
                    cur_snap.solved,
                    serde_json::json!({"step": cur_snap.step, "backend": backend.name()}),
                );
            }
        }
        if !env.is_task_solved() {
            record_budget_timeout(
                &mut core,
                &mut registry,
                config,
                rung_budget,
                &mut symbolic_ns,
            );
        }
        records.push(PilotRecord {
            env: "crafter".to_string(),
            task: TaskKind::Crafter(task).as_str().to_string(),
            config: cfg_label.to_string(),
            epsilon: 0.0,
            budget: rung_budget,
            seed,
            solved: env.is_task_solved(),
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
