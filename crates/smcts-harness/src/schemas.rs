use smcts_core::frame::{ActionSchema, FluentSpec};
use smcts_core::types::{ActionId, FluentId};
use smcts_verifier::{CrafterAction, CrafterTask};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrafterSubgoal {
    GatherWood(u8),
    PlaceTable,
    CraftWoodPickaxe,
    GatherStone(u8),
    GatherCoal(u8),
    CraftStonePickaxe,
    GatherIron(u8),
    PlaceFurnace,
    CraftIronPickaxe,
    CraftWoodSword,
    DefeatZombie,
}

#[must_use]
pub const fn subgoal_fluent_id(sg: CrafterSubgoal) -> FluentId {
    match sg {
        CrafterSubgoal::GatherWood(_) => FluentId(0),
        CrafterSubgoal::PlaceTable => FluentId(1),
        CrafterSubgoal::CraftWoodPickaxe => FluentId(2),
        CrafterSubgoal::GatherStone(_) => FluentId(3),
        CrafterSubgoal::GatherCoal(_) => FluentId(4),
        CrafterSubgoal::CraftStonePickaxe => FluentId(5),
        CrafterSubgoal::GatherIron(_) => FluentId(6),
        CrafterSubgoal::PlaceFurnace => FluentId(7),
        CrafterSubgoal::CraftIronPickaxe => FluentId(8),
        CrafterSubgoal::CraftWoodSword => FluentId(9),
        CrafterSubgoal::DefeatZombie => FluentId(10),
    }
}

#[must_use]
pub fn task_goal_fluent(task: CrafterTask) -> FluentId {
    match task {
        CrafterTask::WoodTable => FluentId(1),
        CrafterTask::StonePickaxe => FluentId(5),
        CrafterTask::IronPickaxe => FluentId(8),
        CrafterTask::SurvivalHazard => FluentId(10),
    }
}

#[must_use]
pub fn crafter_fluent_specs() -> Vec<FluentSpec> {
    (0..=10)
        .map(|id| FluentSpec {
            id: FluentId(id),
            persistent: true,
        })
        .collect()
}

#[must_use]
pub fn crafter_action_schemas() -> Vec<ActionSchema> {
    vec![
        ActionSchema {
            id: ActionId(CrafterAction::Do.as_index() as u16),
            pre: vec![],
            add: vec![FluentId(0)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(CrafterAction::PlaceTable.as_index() as u16),
            pre: vec![(FluentId(0), true)],
            add: vec![FluentId(1)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(CrafterAction::MakeWoodPickaxe.as_index() as u16),
            pre: vec![(FluentId(1), true)],
            add: vec![FluentId(2)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(CrafterAction::MakeStonePickaxe.as_index() as u16),
            pre: vec![(FluentId(1), true), (FluentId(3), true)],
            add: vec![FluentId(5)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(CrafterAction::PlaceFurnace.as_index() as u16),
            pre: vec![(FluentId(3), true)],
            add: vec![FluentId(7)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(CrafterAction::MakeIronPickaxe.as_index() as u16),
            pre: vec![
                (FluentId(1), true),
                (FluentId(7), true),
                (FluentId(6), true),
            ],
            add: vec![FluentId(8)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(CrafterAction::MakeWoodSword.as_index() as u16),
            pre: vec![(FluentId(1), true)],
            add: vec![FluentId(9)],
            del: vec![],
        },
    ]
}

#[must_use]
pub fn zendo_fluent_specs() -> Vec<FluentSpec> {
    vec![
        FluentSpec {
            id: FluentId(0),
            persistent: true,
        },
        FluentSpec {
            id: FluentId(1),
            persistent: true,
        },
    ]
}

#[must_use]
pub fn zendo_action_schemas() -> Vec<ActionSchema> {
    vec![
        ActionSchema {
            id: ActionId(0),
            pre: vec![],
            add: vec![FluentId(1)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(1),
            pre: vec![(FluentId(1), true)],
            add: vec![FluentId(0)],
            del: vec![],
        },
    ]
}
