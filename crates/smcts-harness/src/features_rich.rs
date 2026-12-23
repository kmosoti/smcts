use crate::features::{crafter_goal_anchor, crafter_snapshot_to_features, crafter_subgoal_anchor};
pub use crate::features_zendo_rich::{
    encode_zendo_obs_for_dim, zendo_history_goal_rich_obs, zendo_history_to_rich_obs,
};
use crate::schemas::CrafterSubgoal;
use smcts_jepa::{
    RICH_AUX_DIM, RICH_OBS_INPUT_DIM, encode_crafter, pack_obs_for_dim, pack_obs_rich_crafter,
};
use smcts_verifier::{CrafterSnapshot, CrafterTask, Tile};

fn rel_triple(delta: Option<(i8, i8)>, norm: f32) -> [f32; 3] {
    match delta {
        Some((dx, dy)) => {
            let fx = f32::from(dx);
            let fy = f32::from(dy);
            let d = fx.abs() + fy.abs();
            [
                (fx / norm).clamp(-1.0, 1.0),
                (fy / norm).clamp(-1.0, 1.0),
                (d / norm).clamp(0.0, 1.0),
            ]
        }
        None => [0.0, 0.0, 1.0],
    }
}

fn patch_tile(snap: &CrafterSnapshot, dx: i8, dy: i8) -> Tile {
    let row = (2 + dy) as usize;
    let col = (2 + dx) as usize;
    snap.local_patch
        .get(row * 5 + col)
        .copied()
        .unwrap_or(Tile::Boundary)
}

fn any_adj(snap: &CrafterSnapshot, target: Tile) -> f32 {
    const OFF: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    if OFF
        .iter()
        .any(|&(dx, dy)| patch_tile(snap, dx, dy) == target)
    {
        1.0
    } else {
        0.0
    }
}

fn crafter_aux_and_front(snap: &CrafterSnapshot) -> ([f32; RICH_AUX_DIM], [f32; 2]) {
    let mut aux = [0.0f32; RICH_AUX_DIM];
    aux[0..3].copy_from_slice(&rel_triple(snap.nearest_table, 16.0));
    aux[3..6].copy_from_slice(&rel_triple(snap.nearest_furnace, 16.0));
    aux[6..9].copy_from_slice(&rel_triple(snap.nearest_coal, 16.0));
    aux[9..12].copy_from_slice(&rel_triple(snap.nearest_water, 16.0));
    aux[12] = (f32::from(snap.vitals.food) / 9.0).clamp(0.0, 1.0);
    aux[13] = (f32::from(snap.vitals.drink) / 9.0).clamp(0.0, 1.0);
    let task_idx = match snap.task {
        CrafterTask::GatherWood => 0,
        CrafterTask::WoodTable => 1,
        CrafterTask::WoodPickaxe => 2,
        CrafterTask::StonePickaxe => 3,
        CrafterTask::IronPickaxe => 4,
        CrafterTask::SurvivalHazard => 5,
    };
    aux[14 + task_idx] = 1.0;
    aux[20] = if snap.tables_placed > 0 { 1.0 } else { 0.0 };
    aux[21] = if snap.furnaces_placed > 0 { 1.0 } else { 0.0 };
    aux[22] = if snap.inventory.wood_pickaxe > 0 {
        1.0
    } else {
        0.0
    };
    aux[23] = if snap.inventory.stone_pickaxe > 0 {
        1.0
    } else {
        0.0
    };
    aux[24] = if snap.inventory.iron_pickaxe > 0 {
        1.0
    } else {
        0.0
    };
    aux[25] = (f32::from(snap.inventory.coal) / 4.0).clamp(0.0, 1.0);
    aux[26] = (f32::from(snap.inventory.iron) / 4.0).clamp(0.0, 1.0);
    aux[27] = (f32::from(snap.inventory.stone) / 8.0).clamp(0.0, 1.0);
    aux[28] = any_adj(snap, Tile::Table);
    aux[29] = any_adj(snap, Tile::Furnace);
    aux[30] = any_adj(snap, Tile::Zombie);
    aux[31] = any_adj(snap, Tile::Lava);

    let (fx, fy) = snap.facing.delta();
    let front = patch_tile(snap, fx, fy);
    let has_wp = snap.inventory.wood_pickaxe > 0
        || snap.inventory.stone_pickaxe > 0
        || snap.inventory.iron_pickaxe > 0;
    let has_sp = snap.inventory.stone_pickaxe > 0 || snap.inventory.iron_pickaxe > 0;
    let mineable = match front {
        Tile::Tree | Tile::Zombie | Tile::Water => 1.0,
        Tile::Stone | Tile::Coal if has_wp => 1.0,
        Tile::Iron if has_sp => 1.0,
        _ => 0.0,
    };
    let placeable = if front.is_placeable() { 1.0 } else { 0.0 };
    (aux, [placeable, mineable])
}

#[must_use]
pub fn crafter_snapshot_to_rich_obs(snap: &CrafterSnapshot) -> [f32; RICH_OBS_INPUT_DIM] {
    let base = encode_crafter(&crafter_snapshot_to_features(snap));
    let (aux, front) = crafter_aux_and_front(snap);
    let patch: Vec<u8> = snap.local_patch.iter().map(|t| *t as u8).collect();
    pack_obs_rich_crafter(&base, &aux, &patch, front)
}

#[must_use]
pub fn crafter_subgoal_rich_obs(
    snap: &CrafterSnapshot,
    subgoal: CrafterSubgoal,
) -> [f32; RICH_OBS_INPUT_DIM] {
    let base = crafter_subgoal_anchor(snap, subgoal);
    let (mut aux, front) = crafter_aux_and_front(snap);
    match subgoal {
        CrafterSubgoal::PlaceTable => {
            aux[20] = 1.0;
            aux[28] = 1.0;
        }
        CrafterSubgoal::CraftWoodPickaxe => aux[22] = 1.0,
        CrafterSubgoal::GatherStone(_) => aux[27] = (aux[27] + 0.125).min(1.0),
        CrafterSubgoal::CraftStonePickaxe => aux[23] = 1.0,
        CrafterSubgoal::GatherCoal(_) => aux[25] = (aux[25] + 0.25).min(1.0),
        CrafterSubgoal::GatherIron(_) => aux[26] = (aux[26] + 0.25).min(1.0),
        CrafterSubgoal::PlaceFurnace => {
            aux[21] = 1.0;
            aux[29] = 1.0;
        }
        CrafterSubgoal::CraftIronPickaxe => aux[24] = 1.0,
        CrafterSubgoal::GatherWood(_) => aux[14] = 1.0,
        CrafterSubgoal::CraftWoodSword => {
            aux[20] = 1.0;
            aux[28] = 1.0;
        }
        CrafterSubgoal::DefeatZombie => aux[30] = 1.0,
    }
    let patch: Vec<u8> = snap.local_patch.iter().map(|t| *t as u8).collect();
    pack_obs_rich_crafter(&base, &aux, &patch, front)
}

#[must_use]
pub fn crafter_goal_rich_obs(snap: &CrafterSnapshot) -> [f32; RICH_OBS_INPUT_DIM] {
    let base = crafter_goal_anchor(snap);
    let (mut aux, front) = crafter_aux_and_front(snap);
    match snap.task {
        CrafterTask::GatherWood => {}
        CrafterTask::WoodTable | CrafterTask::SurvivalHazard => aux[20] = 1.0,
        CrafterTask::WoodPickaxe => {
            aux[20] = 1.0;
            aux[22] = 1.0;
        }
        CrafterTask::StonePickaxe => {
            aux[20] = 1.0;
            aux[22] = 1.0;
            aux[23] = 1.0;
        }
        CrafterTask::IronPickaxe => {
            aux[20] = 1.0;
            aux[21] = 1.0;
            aux[22] = 1.0;
            aux[23] = 1.0;
            aux[24] = 1.0;
        }
    }
    let patch: Vec<u8> = snap.local_patch.iter().map(|t| *t as u8).collect();
    pack_obs_rich_crafter(&base, &aux, &patch, front)
}

/// Dense early-milestone progress readout for Phase 1-B harvesting (never mutates verifier oracle).
#[must_use]
pub fn crafter_dense_progress(snap: &CrafterSnapshot) -> f32 {
    if snap.solved {
        return 1.0;
    }
    let inv = snap.inventory;
    let has_t = snap.tables_placed > 0;
    let has_f = snap.furnaces_placed > 0;
    let has_wp = inv.wood_pickaxe > 0 || inv.stone_pickaxe > 0 || inv.iron_pickaxe > 0;
    let has_sp = inv.stone_pickaxe > 0 || inv.iron_pickaxe > 0;
    let has_sw = inv.wood_sword > 0 || inv.stone_sword > 0 || inv.iron_sword > 0;
    let (w, s) = (f32::from(inv.wood), f32::from(inv.stone));
    match snap.task {
        CrafterTask::GatherWood => (w / 2.0).min(0.95),
        CrafterTask::WoodTable => ((w.min(2.0) * 0.35) + if has_t { 0.30 } else { 0.0 }).min(0.95),
        CrafterTask::WoodPickaxe => {
            (w.min(3.0) * 0.15 + if has_t { 0.30 } else { 0.0 } + if has_wp { 0.25 } else { 0.0 })
                .min(0.95)
        }
        CrafterTask::StonePickaxe => {
            let wc = if has_t || has_wp {
                0.20
            } else {
                (w.min(4.0) / 4.0) * 0.20
            };
            let sc = if has_sp { 0.20 } else { s.min(1.0) * 0.20 };
            (wc + if has_t { 0.18 } else { 0.0 } + if has_wp { 0.22 } else { 0.0 } + sc).min(0.95)
        }
        CrafterTask::IronPickaxe => {
            let wc = if has_t || has_wp {
                0.10
            } else {
                (w.min(5.0) / 5.0) * 0.10
            };
            let sc = if has_sp {
                0.15
            } else {
                (s.min(5.0) / 5.0) * 0.15
            };
            (wc + if has_t { 0.10 } else { 0.0 }
                + if has_wp { 0.12 } else { 0.0 }
                + sc
                + if inv.coal > 0 || has_f { 0.08 } else { 0.0 }
                + if has_sp { 0.15 } else { 0.0 }
                + if inv.iron > 0 { 0.12 } else { 0.0 }
                + if has_f { 0.12 } else { 0.0 })
            .min(0.95)
        }
        CrafterTask::SurvivalHazard => {
            let wc = if has_t || has_sw {
                0.25
            } else {
                (w.min(3.0) / 3.0) * 0.25
            };
            (wc + if has_t { 0.25 } else { 0.0 } + if has_sw { 0.30 } else { 0.0 }).min(0.95)
        }
    }
}

/// Ordinal milestone ladder `0..=11` for diagnostic tracking (`milestones.jsonl`).
#[must_use]
pub fn crafter_highest_milestone(snap: &CrafterSnapshot) -> u8 {
    let inv = snap.inventory;
    if snap.solved {
        11
    } else if inv.iron_pickaxe > 0 || snap.zombies_defeated > 0 {
        10
    } else if snap.furnaces_placed > 0 {
        9
    } else if inv.iron > 0 {
        8
    } else if inv.coal > 0 {
        7
    } else if inv.stone_pickaxe > 0 {
        6
    } else if inv.stone > 0 {
        5
    } else if inv.wood_pickaxe > 0 || inv.wood_sword > 0 {
        4
    } else if snap.tables_placed > 0 {
        3
    } else if inv.wood >= 2 {
        2
    } else if inv.wood >= 1 {
        1
    } else {
        0
    }
}

#[must_use]
pub fn encode_crafter_obs_for_dim(input_dim: usize, snap: &CrafterSnapshot) -> Vec<f32> {
    if input_dim == RICH_OBS_INPUT_DIM {
        return crafter_snapshot_to_rich_obs(snap).to_vec();
    }
    let obs_f = encode_crafter(&crafter_snapshot_to_features(snap));
    let patch: Vec<u8> = snap.local_patch.iter().map(|t| *t as u8).collect();
    pack_obs_for_dim(input_dim, &obs_f, &patch, None)
}
