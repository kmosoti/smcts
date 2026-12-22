use crate::a2ui::BackjumpArc;
use crate::config::AblationConfig;
use crate::core_loop::{
    find_or_alloc_query_cell, handle_refutation_at_step, is_cell_blocked, parse_rollout_directive,
    record_budget_timeout,
};
use crate::crafter_plan::{is_benign_facing_turn, is_concrete_violation, next_subgoal};
use crate::features::crafter_snapshot_to_features;
use crate::live_emitter::LiveEmitter;
use crate::neural_crafter_aux::{
    budget_ladder_upto, build_crafter_record, emit_crafter_step_frame, make_cegar_policy,
    make_conformal_schedule, propose_crafter_candidate, resolve_crafter_anchor,
    select_crafter_candidate,
};
use crate::neural_eval::{
    NeuralBackend, NeuralCemPlanInput, NeuralPerfCounters, NeuralRunOptions, neural_cem_plan,
    push_cell_witness,
};
use crate::schemas::{crafter_action_schemas, crafter_fluent_specs, task_goal_fluent};
use crate::telemetry::PilotRecord;
use smcts_bridge::CellRegistry;
use smcts_core::provenance::AtomKind;
use smcts_core::types::{CellId, Lit, Stage};
use smcts_core::{Directive, Mode, Observation, SmctsCore};
use smcts_jepa::{DOMAIN_CRAFTER, NEURAL_LATENT_DIM, encode_crafter, pack_obs_input};
use smcts_verifier::{CrafterConfig, CrafterEnv, CrafterTask};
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
    let ladder = budget_ladder_upto(max_budget);
    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(256));
    let mut core = SmctsCore::new(config.core_config(ladder[0]));
    let mut registry = CellRegistry::new();
    let mut witnesses: BTreeMap<CellId, Vec<([f32; 24], bool)>> = BTreeMap::new();
    let sched = make_conformal_schedule(ckpt.effective_linf_quantile(), config, opts.annealed);
    let policy = make_cegar_policy(config);
    let horizon = if opts.cem_horizon == 0 {
        3
    } else {
        opts.cem_horizon
    };

    let goal_var = core.register_atom(AtomKind::Fluent(Stage(0), task_goal_fluent(task)));
    let _ = core.set_goal(vec![Lit::pos(goal_var)]);
    let fluents = crafter_fluent_specs();
    let schemas = crafter_action_schemas();
    let mu_prior = ckpt.project_to_cell(&[0.0f32; NEURAL_LATENT_DIM]);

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
            let goal_anchor = resolve_crafter_anchor(
                backend,
                &snap,
                subgoal,
                &patch,
                z_cell,
                opts.target_anchor,
                perf,
            )?;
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
                    goal_anchor: config.r_plus_clamping().then_some(&goal_anchor),
                    exclusions: &rctx.exclusions,
                    cfg: config,
                    conformal_r: margin,
                    annealed: opts.annealed,
                    control_mode: opts.control_mode,
                    hint_action: rctx.hint_action.map(|a| a.0 as usize),
                    denoiser_weight: opts.denoiser_weight,
                    disagreement_threshold: opts.disagreement_threshold,
                    potential_shaping: opts.potential_shaping,
                    budget: rung_budget,
                    horizon,
                    seed: cem_seed,
                },
                perf,
            )?;
            predictor_evals += cem_res.evals;
            ood_events += cem_res.ood_hits;
            pending_mid_lit = None;

            let cell_blocked = is_cell_blocked(config, &rctx.exclusions, &q_cell, &z_cell);
            let candidate = select_crafter_candidate(
                &env,
                subgoal,
                &cem_res.actions,
                opts.control_mode.allow_oracle_fallback(),
                cell_blocked,
                cem_res.disagreement_stop,
            );
            if candidate.is_empty() {
                failed_attempts += 4;
                continue;
            }

            let (st, sg_var, aids, next_dir) = propose_crafter_candidate(
                &mut core,
                q_cell.id,
                &snap,
                task,
                subgoal,
                &candidate,
                &fluents,
                &schemas,
                goal_var,
                rung_budget,
                &mut last_encoded_stage,
            )?;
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
                emit_crafter_step_frame(
                    em,
                    backend.name(),
                    task,
                    cfg_label,
                    &env,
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
        if !env.is_task_solved() {
            record_budget_timeout(
                &mut core,
                &mut registry,
                config,
                rung_budget,
                &mut symbolic_ns,
            );
        }
        records.push(build_crafter_record(
            task,
            cfg_label,
            rung_budget,
            seed,
            &env,
            predictor_evals,
            verifier_calls,
            symbolic_ns,
            ood_events,
            &core,
        ));
    }
    Ok(records)
}
