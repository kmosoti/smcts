use smcts_verifier::{CrafterConfig, CrafterEnv, CrafterTask};

#[test]
fn regression_seed_17172649557133587586_all_tasks_reachable() {
    let seed = 17_172_649_557_133_587_586_u64;
    for task in [
        CrafterTask::WoodTable,
        CrafterTask::StonePickaxe,
        CrafterTask::IronPickaxe,
        CrafterTask::SurvivalHazard,
    ] {
        let env = CrafterEnv::new(CrafterConfig::new(task, seed));
        assert!(
            env.has_reachable_requirements(),
            "regression seed {seed} failed reachability for {task:?}"
        );
    }
}

#[test]
fn edge_case_seeds_0_to_256_all_tasks_reachable() {
    for seed in 0..=256_u64 {
        for task in [
            CrafterTask::WoodTable,
            CrafterTask::StonePickaxe,
            CrafterTask::IronPickaxe,
            CrafterTask::SurvivalHazard,
        ] {
            let env = CrafterEnv::new(CrafterConfig::new(task, seed));
            assert!(
                env.has_reachable_requirements(),
                "seed {seed} failed reachability for {task:?}"
            );
        }
    }
}
