use crate::a2ui::BackjumpArc;
use crate::config::{AblationConfig, ControlMode, ExecMode};
use crate::core_loop::{
    find_or_alloc_query_cell_with_radius, is_cell_blocked, parse_rollout_directive,
    record_budget_timeout,
};
use crate::crafter_plan::next_subgoal;
use crate::features_rich::{crafter_highest_milestone, encode_crafter_obs_for_dim};
use crate::live_emitter::LiveEmitter;
use crate::neural_crafter_aux::{
    CrafterStateKey, budget_ladder_upto, build_crafter_record, crafter_allowed_mask,
    crafter_state_key, emit_crafter_step_frame, make_cegar_policy, make_conformal_schedule,
    propose_crafter_candidate, resolve_crafter_anchor, select_crafter_candidate,
};
pub use crate::neural_crafter_step::run_neural_crafter;
use crate::neural_crafter_step::{
    CrafterHintKey, CrafterVerifyState, build_crafter_diag, verify_and_apply_crafter,
};
use crate::neural_diag::CrafterEpisodeDiag;
use crate::neural_eval::{
    NeuralBackend, NeuralCemExtOpts, NeuralCemPlanInput, NeuralPerfCounters, NeuralRunOptions,
    neural_cem_plan_ext,
};
use crate::schemas::{
    crafter_action_schemas, crafter_fluent_specs, subgoal_fluent_id, task_goal_fluent,
};
use crate::telemetry::PilotRecord;
use smcts_bridge::CellRegistry;
use smcts_core::provenance::AtomKind;
use smcts_core::types::{CellId, Lit, Stage};
use smcts_core::{Directive, Mode, SmctsCore};
use smcts_jepa::{CRAFTER_ACTION_COUNT, DOMAIN_CRAFTER};
use smcts_verifier::{CrafterConfig, CrafterEnv, CrafterTask};
use std::collections::BTreeMap;
use std::time::Instant;

#[allow(clippy::too_many_arguments)]
pub fn run_neural_crafter_with_diag(
    backend: &NeuralBackend<'_>,
    ensemble: &[NeuralBackend<'_>],
    task: CrafterTask,
    config: AblationConfig,
    opts: NeuralRunOptions,
    max_budget: u32,
    seed: u64,
    perf: &mut NeuralPerfCounters,
    mut emitter: Option<&mut LiveEmitter>,
) -> Result<(Vec<PilotRecord>, Vec<CrafterEpisodeDiag>), String> {
    let ckpt = backend.ckpt();
    let cfg_label = opts.config_label(config);
    let ladder = budget_ladder_upto(max_budget);
    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(256));
    let mut core = SmctsCore::new(config.core_config(ladder[0]));
    let mut registry = CellRegistry::new();
    let mut witnesses: BTreeMap<CellId, Vec<([f32; 24], bool)>> = BTreeMap::new();
    let mut refuted_actions: BTreeMap<CrafterStateKey, [bool; CRAFTER_ACTION_COUNT]> =
        BTreeMap::new();
    let sched = make_conformal_schedule(ckpt.effective_linf_quantile(), config, opts.annealed);
    let policy = make_cegar_policy(config);
    let (eff_anchor, eff_excl, eff_hints) = (
        opts.eff_use_anchor(config),
        opts.eff_use_exclusions(config),
        opts.eff_use_hints(config),
    );
    let horizon = if opts.cem_horizon == 0 {
        5
    } else {
        opts.cem_horizon
    };
    let cell_radius = if config.cegar_d_max() > 0 { 0.10 } else { 0.04 };
    let ext_opts = NeuralCemExtOpts {
        exact_enum: false,
        value_weight: opts.value_weight,
        policy_weight: opts.policy_weight,
        feas_log_weight: opts.feas_log_weight,
    };

    let goal_var = core.register_atom(AtomKind::Fluent(Stage(0), task_goal_fluent(task)));
    let _ = core.set_goal(vec![Lit::pos(goal_var)]);
    let fluents = crafter_fluent_specs();
    let schemas = crafter_action_schemas();
    let mu_prior = ckpt.domain_mu_prior_cell(DOMAIN_CRAFTER);
    let mut verified_hints: BTreeMap<CrafterHintKey, usize> = BTreeMap::new();

    let mut records = Vec::with_capacity(ladder.len());
    let mut diags = Vec::with_capacity(ladder.len());
    let (mut symbolic_ns, mut predictor_evals, mut verifier_calls, mut ood_events) =
        (0u64, 0usize, 0usize, 0usize);
    let (mut total_iters, mut failed_attempts) = (0u32, 0u32);
    let (mut max_milestone, mut rejected_plans, mut prefix_steps, mut r_minus_blocks) =
        (0u8, 0u32, 0u32, 0u32);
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
            max_milestone = max_milestone.max(crafter_highest_milestone(&snap));
            let patch: Vec<u8> = snap.local_patch.iter().map(|t| *t as u8).collect();
            let obs_vec = encode_crafter_obs_for_dim(ckpt.arch.input_dim, &snap);
            let z_neural = backend.encode_slice(&obs_vec, DOMAIN_CRAFTER, perf)?;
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
            let excl_margin = if eff_excl {
                (margin * 0.12).clamp(0.01, 0.05)
            } else {
                0.0
            };
            let hkey = (
                subgoal_fluent_id(subgoal).0 as u8,
                snap.player_x,
                snap.player_y,
                snap.inventory.wood.min(4),
                snap.tables_placed.min(1) as u8,
                snap.inventory.wood_pickaxe.min(1),
                snap.inventory.stone.min(4),
            );
            let skey = crafter_state_key(&snap);
            let mask_opt = if eff_excl && opts.control_mode != ControlMode::Oracle {
                let m = crafter_allowed_mask(&refuted_actions, skey);
                if m.is_some() {
                    r_minus_blocks += 1;
                }
                m
            } else {
                None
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

            let cem_seed = seed
                .wrapping_mul(0x9e37_79b9)
                .wrapping_add(u64::from(total_iters));
            let cem_res = neural_cem_plan_ext(
                &NeuralCemPlanInput {
                    backend,
                    ensemble,
                    domain_id: DOMAIN_CRAFTER,
                    z_curr: &z_neural,
                    mu_prior: &mu_prior,
                    goal_anchor: eff_anchor.then_some(&goal_anchor),
                    exclusions: &rctx.exclusions,
                    cfg: config,
                    conformal_r: excl_margin,
                    annealed: opts.annealed,
                    control_mode: opts.control_mode,
                    hint_action: eff_hints
                        .then(|| verified_hints.get(&hkey).copied())
                        .flatten(),
                    allowed_actions: mask_opt.as_ref().map(|m| m.as_slice()),
                    denoiser_weight: opts.denoiser_weight,
                    disagreement_threshold: opts.disagreement_threshold,
                    potential_shaping: opts.potential_shaping,
                    budget: rung_budget,
                    horizon,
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
            let mut candidate = select_crafter_candidate(
                &env,
                subgoal,
                &cem_res.actions,
                opts.control_mode.allow_oracle_fallback(),
                cell_blocked,
                cem_res.disagreement_stop,
            );
            if opts.control_mode == ControlMode::RandomStep
                || (opts.exec_mode == ExecMode::Receding
                    && !opts.control_mode.allow_oracle_fallback())
            {
                candidate.truncate(1);
            }
            if candidate.is_empty() {
                failed_attempts += 1;
                rejected_plans += 1;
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
                failed_attempts += 1;
                rejected_plans += 1;
                continue;
            }

            let mut vstate = CrafterVerifyState {
                env: &mut env,
                core: &mut core,
                registry: &mut registry,
                witnesses: &mut witnesses,
                refuted_actions: &mut refuted_actions,
                verified_hints: &mut verified_hints,
                max_milestone: &mut max_milestone,
                failed_attempts: &mut failed_attempts,
                rejected_plans: &mut rejected_plans,
                prefix_steps: &mut prefix_steps,
                verifier_calls: &mut verifier_calls,
                symbolic_ns: &mut symbolic_ns,
                pending_mid_lit: &mut pending_mid_lit,
                last_cut: &mut last_cut,
            };
            verify_and_apply_crafter(
                &mut vstate,
                &snap,
                &candidate,
                &aids,
                &q_cell,
                st,
                sg_var,
                goal_var,
                &z_cell,
                hkey,
                skey,
                config,
                policy,
                opts.exec_mode,
                eff_excl,
                cell_blocked,
                rung_budget,
            )?;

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
        max_milestone = max_milestone.max(crafter_highest_milestone(&env.snapshot()));
        let rec = build_crafter_record(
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
        );
        diags.push(build_crafter_diag(
            task,
            cfg_label,
            seed,
            &rec,
            max_milestone,
            rejected_plans,
            prefix_steps,
            r_minus_blocks,
        ));
        records.push(rec);
    }
    Ok((records, diags))
}
