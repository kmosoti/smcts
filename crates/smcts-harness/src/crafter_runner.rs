use crate::a2ui::BackjumpArc;
use crate::a2ui_build::{
    build_continuous_latent, build_symbolic_strata, crafter_env_model, emit_step_frame,
};
use crate::config::{AblationConfig, BUDGET_LADDER};
use crate::core_loop::{
    cem_config_for_rollout, find_or_alloc_query_cell, handle_refutation, is_cell_blocked,
    parse_rollout_directive, push_residual, record_budget_timeout, sync_cell_lit,
};
use crate::crafter_plan::{
    guided_segment, is_benign_facing_turn, is_concrete_violation, next_subgoal,
};
use crate::features::{calibrate_conformal, crafter_goal_anchor, crafter_snapshot_to_features};
use crate::live_emitter::LiveEmitter;
use crate::schemas::{
    crafter_action_schemas, crafter_fluent_specs, subgoal_fluent_id, task_goal_fluent,
};
use crate::telemetry::PilotRecord;
use smcts_bridge::CellRegistry;
use smcts_core::SmctsCore;
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{ActionId, Lit, Stage};
use smcts_core::{Directive, Mode, Observation};
use smcts_jepa::{CemPlanner, EpsilonLevel, encode_crafter};
use smcts_verifier::{CrafterAction, CrafterConfig, CrafterEnv, CrafterTask};
use std::time::Instant;

fn action_to_id(a: CrafterAction) -> ActionId {
    ActionId(a.as_index() as u16)
}

pub fn run_crafter_ladder(
    task: CrafterTask,
    config: AblationConfig,
    epsilon: EpsilonLevel,
    max_budget: u32,
    seed: u64,
) -> Result<Vec<PilotRecord>, String> {
    run_crafter_ladder_live(task, config, epsilon, max_budget, seed, None, 0)
}

pub fn run_crafter_ladder_live(
    task: CrafterTask,
    config: AblationConfig,
    epsilon: EpsilonLevel,
    max_budget: u32,
    seed: u64,
    mut emitter: Option<&mut LiveEmitter>,
    step_delay_ms: u64,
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

    let mut env = CrafterEnv::new(CrafterConfig::new(task, seed).with_max_steps(256));
    let mut core = SmctsCore::new(config.core_config(ladder[0]));
    let mut registry = CellRegistry::new();
    let mut residuals: Vec<f32> = vec![0.02, 0.04, 0.06, 0.09];
    let mut symbolic_ns = 0u64;
    let mut predictor_evals = 0usize;
    let mut verifier_calls = 0usize;
    let mut ood_events = 0usize;
    let mut last_cut: Option<BackjumpArc> = None;

    let goal_var = core.register_atom(AtomKind::Fluent(Stage(0), task_goal_fluent(task)));
    let _ = core.set_goal(vec![Lit::pos(goal_var)]);
    let fluents = crafter_fluent_specs();
    let schemas = crafter_action_schemas();
    let mu_prior = encode_crafter(&crafter_snapshot_to_features(&env.snapshot()));
    let mut records = Vec::with_capacity(ladder.len());
    let mut total_iters = 0u32;
    let mut failed_attempts = 0u32;
    let mut pending_mid_lit: Option<Lit> = None;
    let mut last_encoded_stage: Option<Stage> = None;

    for (rung_idx, &rung_budget) in ladder.iter().enumerate() {
        if rung_idx > 0 {
            let t0 = Instant::now();
            core.escalate_budget(rung_budget);
            symbolic_ns += t0.elapsed().as_nanos() as u64;
        }

        let rung_step_cap = (rung_budget * 3) / 4;
        while !env.is_task_solved()
            && env.snapshot().alive
            && (u32::from(env.snapshot().step) + failed_attempts) < rung_step_cap
            && !matches!(core.mode(), Mode::Halt(_))
        {
            total_iters += 1;
            let snap = env.snapshot();
            let z_curr = encode_crafter(&crafter_snapshot_to_features(&snap));
            let anchor = crafter_goal_anchor(&snap);
            let subgoal = next_subgoal(&snap);

            let t_sym = Instant::now();
            let margin = calibrate_conformal(&residuals, 3, config.conformal_enabled());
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
            let (q_cell, _) = find_or_alloc_query_cell(&mut core, &mut registry, &z_curr, true);
            symbolic_ns += t_sym.elapsed().as_nanos() as u64;

            let cem_cfg = cem_config_for_rollout(&rctx, pending_mid_lit, 3, 17);
            pending_mid_lit = None;
            let energy_cfg = config.energy_config(margin);
            let cem = CemPlanner::new(cem_cfg, energy_cfg);
            let cem_seed = seed
                .wrapping_mul(0x9e37_79b9)
                .wrapping_add(u64::from(total_iters));
            let cem_out = cem.optimize(
                &z_curr,
                &mu_prior,
                Some(&anchor),
                &rctx.exclusions,
                epsilon,
                cem_seed,
            );
            predictor_evals += cem_out.predictor_step_evals;
            ood_events += cem_out.ood_events;

            let guided = guided_segment(&env, subgoal);
            let cem_actions: Vec<CrafterAction> = cem_out
                .candidates
                .first()
                .map(|c| {
                    c.actions
                        .iter()
                        .filter_map(|&idx| CrafterAction::from_index(idx as u8))
                        .collect()
                })
                .unwrap_or_else(|| vec![CrafterAction::Noop]);

            let cell_blocked = is_cell_blocked(config, &rctx.exclusions, &q_cell, &z_curr);
            let candidate_actions = if !config.r_plus_clamping() {
                cem_actions
            } else if cell_blocked {
                vec![CrafterAction::Noop]
            } else if cem_out.false_affordances_seen > 0
                && (total_iters % 3 == 1)
                && !cem_actions.is_empty()
            {
                cem_actions
            } else if let Some(hint_aid) = rctx.hint_action
                && rctx.warm_start_hit
                && guided.first().is_some_and(|a| action_to_id(*a) == hint_aid)
            {
                guided.clone()
            } else {
                guided.clone()
            };

            if candidate_actions.is_empty() {
                failed_attempts += 4;
                continue;
            }

            let st = core.stage();
            let t_sym2 = Instant::now();
            let sg_var = core.register_atom(AtomKind::Fluent(st, subgoal_fluent_id(subgoal)));
            let mut action_ids = Vec::with_capacity(candidate_actions.len());
            for (idx, &act) in candidate_actions.iter().enumerate() {
                let aid = action_to_id(act);
                core.register_atom(AtomKind::Action(
                    Stage(st.0.saturating_add(idx as u16)),
                    aid,
                ));
                action_ids.push(aid);
            }
            let _ = sync_cell_lit(&mut core, q_cell.id);
            let bp_bytes = epsilon.basis_points().to_le_bytes();
            let pkey = PhaseKey::from_bytes(
                &[snap.player_x, snap.player_y, snap.inventory.wood],
                &[task as u8, subgoal_fluent_id(subgoal).0 as u8],
                &bp_bytes,
            );
            let need_frame = last_encoded_stage.is_none_or(|prev| st.0 > prev.0);
            if need_frame {
                last_encoded_stage = Some(st);
            }
            let next_dir = core
                .step(Observation::CandidateProposed {
                    actions: action_ids.clone(),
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
                .map_err(|e| format!("core propose error: {e}"))?;
            symbolic_ns += t_sym2.elapsed().as_nanos() as u64;

            if !matches!(next_dir, Directive::RequestVerify { .. }) {
                if matches!(next_dir, Directive::Done(_)) {
                    break;
                }
                failed_attempts += 4;
                continue;
            }

            verifier_calls += 1;
            let check = env.verify_segment(&candidate_actions);
            let z_after_sim = encode_crafter(&crafter_snapshot_to_features(&check.final_snapshot));
            if let Some(cand) = cem_out.candidates.first() {
                push_residual(&mut residuals, &cand.terminal_z, &z_after_sim);
            }

            let hard_fail =
                !check.ok && !is_benign_facing_turn(&candidate_actions, &check.violations);

            if !hard_fail && !cell_blocked {
                for &act in &candidate_actions {
                    let out = env.step(act);
                    if out.solved || !out.alive {
                        break;
                    }
                }
                let solved = env.is_task_solved();
                let next_st = Stage(st.0.saturating_add(candidate_actions.len().max(1) as u16));
                let committed = if solved {
                    vec![Lit::pos(sg_var), Lit::pos(goal_var)]
                } else {
                    vec![Lit::pos(sg_var)]
                };
                let t_v = Instant::now();
                let _ = core
                    .step(Observation::Verified {
                        goal_reached: solved,
                        committed_lits: committed,
                        next_stage: next_st,
                    })
                    .map_err(|e| format!("core verified error: {e}"))?;
                symbolic_ns += t_v.elapsed().as_nanos() as u64;
            } else {
                failed_attempts += if cell_blocked { 8 } else { 2 };
                let mut z_good = z_curr;
                if let Some(first_good) = guided.first() {
                    let gcheck = env.verify_segment(&[*first_good]);
                    z_good = encode_crafter(&crafter_snapshot_to_features(&gcheck.final_snapshot));
                }
                let spurious = !is_concrete_violation(&check.violations) || cell_blocked;
                let (mid, cut) = handle_refutation(
                    &mut core,
                    &mut registry,
                    config,
                    &q_cell,
                    st,
                    &action_ids,
                    &z_good,
                    &z_after_sim,
                    spurious,
                    &mut symbolic_ns,
                )?;
                pending_mid_lit = mid;
                if cut.is_some() {
                    last_cut = cut;
                }
            }

            if let Some(em) = emitter.as_deref_mut() {
                let cur_snap = env.snapshot();
                let cur_z = encode_crafter(&crafter_snapshot_to_features(&cur_snap));
                emit_step_frame(
                    Some(em),
                    step_delay_ms,
                    "crafter_step",
                    "Grid2D",
                    crafter_env_model(&env, &cur_snap),
                    build_symbolic_strata(&core, &registry, last_cut.clone()),
                    build_continuous_latent(
                        &cur_z,
                        &mu_prior,
                        &anchor,
                        &rctx.exclusions,
                        &cem_out,
                        &energy_cfg,
                        ood_events,
                    ),
                    format!(
                        "crafter:{task:?} {} eps={}",
                        config.as_str(),
                        epsilon.as_f64()
                    ),
                    config.as_str(),
                    epsilon.as_f64(),
                    cur_snap.solved,
                    serde_json::json!({"step": cur_snap.step, "solved": cur_snap.solved}),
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
            task: format!("{task:?}"),
            config: config.as_str().to_string(),
            epsilon: epsilon.as_f64(),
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
