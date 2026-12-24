# Discovery Register

What we have learned, where the evidence is, and which test fails if a change undoes it. `cargo xtask discoveries` checks this table in CI.

- A row is never deleted. If later evidence overturns it, edit the claim to say so and link that evidence.
- A guard is `file::test`, or `none:` with the reason. Unguarded rows are open work, not settled safety.
- A guard pins the *mechanism* behind a discovery at small scale. It does not re-run the experiment.

## Agent runtime

| Id | Discovery | Evidence | Guard |
|---|---|---|---|
| D1 | Replaying "the last move that worked here" is the leading suspect for `A3` losing to `B0`, so a stale hint must yield to the policy. Not yet isolated by an ablation | [peer review](phase2-peer-review.md) | `crates/smcts-harness/tests/phase1c_oracles.rs::policy_prior_suppresses_stale_hint_action_override` |
| D2 | A failure may only ban the part of a cell where it happened, never a place where the same move worked | [Phase 1-A synthesis](phase1a-multidimensional-synthesis.md) | `crates/smcts-harness/tests/phase1a_policy.rs::spurious_split_bans_only_infeasible_child_and_never_positive_witness` |
| D3 | Refuted Zendo guesses must not be paid for twice | [Phase 1-B findings](phase1b-findings.md) | `crates/smcts-harness/tests/zendo_codec_replay.rs::masked_zendo_never_double_charges_refuted_submissions` |
| D4 | Training data must not leak the answer: harvest and evaluation see the same inputs | [Phase 1-A synthesis](phase1a-multidimensional-synthesis.md) | `crates/smcts-harness/tests/zendo_codec_replay.rs::zendo_harvest_replays_identically_through_eval_policy_and_has_no_oracle_leak` |
| D5 | Only 0.39% of Crafter moves are rejected, so refutation cannot close the Crafter gap | [iteration proposal](phase2-iteration-proposal.md) | none: needs the trained checkpoint and a full Crafter run |
| D6 | The "denoiser" head is a gauge of understanding: it predicts the model's own error, so less noise means more understood. The planner currently uses it to avoid what it does not understand | [Meadow](phase2-meadow-world.md) | none: needs three training runs; replay with `meadow gauge` |
| D21 | The first move of a multi-move plan is not a label for one state. Training on it hid every table placement and left the policy unable to pass the first task; a teacher must finish the task when followed one step at a time | [Phase 1-C review](phase1c-review.md) | `crates/smcts-harness/tests/teacher_step.rs::the_teacher_finishes_tasks_when_followed_step_by_step` |
| D22 | Always taking the top imagined score makes the agent pace and lose to its own policy. Imagination may tilt the policy's odds, not replace them, and stops at the gauge's limit | [Planning horizon](phase2-planning-horizon.md) | `crates/smcts-harness/tests/guided_planner.rs::guided_plans_tilt_the_policy_respect_the_mask_and_stop_at_the_noise_limit` |
| D23 | Practising 20 steps ahead keeps far imagination useful (error at 50 steps 0.66 against 1.11), but ties 5-step practice on Crafter at both small and full size (768 wide, `p = 1.0` policy, `p = 0.63` matched CEM); at full size `H=20` beats `H=5` on Zendo (`p = 0.039` masked, `p = 0.047` unmasked) | [Planning horizon](phase2-planning-horizon.md), [Phase 1-D findings](phase1d-findings.md) | none: needs six full-size training runs |
| D24 | Repaired teacher labels at full size (width 768, 100% rollout coverage) lift pure policy alone from `47/288` (`t9`) to `222–235/288` (`p = 7.1e-15`), beating `t9` with its planner (`200/288`) and lifting `IronPickaxe` from `5` to `14–24/48`, while the old random-continuation CEM planner degrades repaired full-size models by `11–24` solves (`13.7–20.0` on `A3`, `p = 9.4e-4` in `H=5`, `p = 2.4e-5` in `H=20` `cem-20`; `H=20` `cem-5 B0` `-11.0`, `p = 0.21`) | [Phase 1-D findings](phase1d-findings.md) | none: needs six full-size GPU training runs and 48-map evaluation |
| D25 | Coupling `steps_per_epoch` to total dataset row count (`neural_train.rs:93`) cuts 10-epoch optimizer steps by `29.6%` (`15,060 -> 10,600`) when repaired Crafter episodes finish sooner, coinciding with Zendo regression (`136 -> 108.3` `H=5`, `124.7` `H=20` unmasked) and Phase 1-D Gate 4 failure (`EM-018`; causal sufficiency untested pending controlled rerun) | [Phase 1-D findings](phase1d-findings.md) | none: open training-loop decoupling fix for follow-up slice |
| D26 | State-decoded audit of `train.bin` exposed `500,261` infeasible `make_*` teacher labels in `1,235,735` non-contrastive Crafter rows (`40.5%`; `376,995` when executed; `837,233 / 1,966,657 = 42.6%` across all Crafter policy rows including contrastive probes) from `next_subgoal` omitting post-table wood/coal checks (`97.3%` `wood == 0`), curriculum `st_mod == 1` zero-wood handoffs (`15.2%`), and `path_to_craft_iron` non-adjacent furnace fallbacks (`12,413` rows with `wood/coal/iron >= 1`, `EM-017`) | [Phase 1-D findings](phase1d-findings.md) | none: open `next_subgoal`, curriculum `st_mod == 1`, and `path_to_craft_iron` fix for follow-up slice |

## Proof search

| Id | Discovery | Evidence | Guard |
|---|---|---|---|
| D7 | A goal refuted by truth table stays refuted, so pruning it is always safe | [Metamath testbed](phase2-metamath-testbed.md) | `crates/smcts-verifier/tests/metamath_refuter.rs::refuted_states_never_recover` |
| D8 | Every proof the search claims is accepted by the kernel | [Metamath testbed](phase2-metamath-testbed.md) | `crates/smcts-harness/tests/metamath_probe.rs::probe_is_deterministic_and_every_claimed_proof_verifies` |

## Shared world

| Id | Discovery | Evidence | Guard |
|---|---|---|---|
| D9 | Watching others teaches, at every map size | [Meadow](phase2-meadow-world.md) | `spikes/meadow/src/guards.rs::watching_beats_being_alone_at_every_size` |
| D10 | Honest teaching beats silent example, at every map size | [Meadow](phase2-meadow-world.md) | `spikes/meadow/src/guards.rs::honest_teaching_beats_silence_at_every_size` |
| D11 | A teacher who models the listener beats one who says random true things | [Meadow](phase2-meadow-world.md) | `spikes/meadow/src/guards.rs::modelling_the_listener_beats_random_truths` |
| D12 | Different pasts beat identical pasts once agents meet | [Meadow](phase2-meadow-world.md) | `spikes/meadow/src/guards.rs::different_pasts_beat_identical_pasts_when_they_meet` |
| D13 | An exam that rewards confidence is gamed by babble. A proper scoring rule is not | [Meadow](phase2-meadow-world.md) | `spikes/meadow/src/guards.rs::proper_exam_gives_nothing_for_babble` |
| D14 | Teaching evolves when teachers are paid for their own students, not for strangers' | [Meadow](phase2-meadow-world.md) | `spikes/meadow/src/guards.rs::teaching_evolves_for_own_students_not_strangers` |
| D15 | Populations can evolve private codes that work inside and mislead outside. An outsider exam catches them | [Meadow](phase2-meadow-world.md) | `spikes/meadow/src/guards.rs::outsider_exam_catches_a_private_code` |
| D16 | Speech is worth more the less any one agent can see of the world | [Meadow](phase2-meadow-world.md) | `spikes/meadow/src/guards.rs::speech_is_worth_more_when_nobody_can_see_everything` |
| D17 | The recorded Meadow gates reproduce byte for byte | [Meadow](phase2-meadow-world.md) | `spikes/meadow/tests/recorded.rs::brier_gates` |
| D18 | The neural model learns to play from imitation on 9 x 9 maps and plays larger ones as well | [Meadow](phase2-meadow-world.md) | none: needs about a minute of training per run; replay with `meadow instinct` |
| D19 | Mixing clear and foggy lessons teaches the model to see through noise; fixed heavy noise on every lesson ruins it. The denoised model is bolder and needs the rulebook to stay safe | [Meadow](phase2-meadow-world.md) | none: needs six training runs; replay with `meadow denoise` |
| D20 | The gauge tracks true error (rank correlation about 0.69) and falls as the model learns, but only relative to a constant guess: raw readings cannot be compared between checkpoints. Chasing high readings did not help a lone learner | [Meadow](phase2-meadow-world.md) | none: needs three training runs; replay with `meadow gauge` |
