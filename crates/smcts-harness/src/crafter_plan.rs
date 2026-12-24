use crate::crafter_path::{
    DIRS, bfs_path_where_rotated, dirs_rotated, keeps_targets_reachable, path_to_interact_rotated,
};
use crate::schemas::CrafterSubgoal;
use crate::teacher_room::furnace_step;
use smcts_verifier::{
    CrafterAction, CrafterEnv, CrafterSnapshot, CrafterTask, CrafterViolation, SegmentViolation,
    Tile,
};

#[must_use]
pub fn is_benign_facing_turn(segment: &[CrafterAction], violations: &[SegmentViolation]) -> bool {
    !violations.is_empty()
        && violations.iter().all(|v| {
            v.violation == CrafterViolation::BlockedTerrain
                && matches!(
                    v.action,
                    CrafterAction::MoveLeft
                        | CrafterAction::MoveRight
                        | CrafterAction::MoveUp
                        | CrafterAction::MoveDown
                )
                && segment.get(v.step_index + 1).is_some_and(|next| {
                    !matches!(
                        next,
                        CrafterAction::MoveLeft
                            | CrafterAction::MoveRight
                            | CrafterAction::MoveUp
                            | CrafterAction::MoveDown
                    )
                })
        })
}

#[must_use]
pub fn is_concrete_violation(violations: &[SegmentViolation]) -> bool {
    violations.iter().any(|v| {
        matches!(
            v.violation,
            CrafterViolation::MissingTable
                | CrafterViolation::MissingFurnace
                | CrafterViolation::MissingWoodPickaxe
                | CrafterViolation::MissingStonePickaxe
                | CrafterViolation::LowResource
                | CrafterViolation::VitalsDepleted
        )
    })
}

#[must_use]
pub fn next_subgoal(snap: &CrafterSnapshot) -> CrafterSubgoal {
    match snap.task {
        CrafterTask::GatherWood => CrafterSubgoal::GatherWood(2),
        CrafterTask::WoodTable => {
            if snap.inventory.wood < 2 && snap.tables_placed == 0 {
                CrafterSubgoal::GatherWood(2)
            } else {
                CrafterSubgoal::PlaceTable
            }
        }
        CrafterTask::WoodPickaxe => {
            if snap.tables_placed == 0 && snap.inventory.wood < 3 {
                CrafterSubgoal::GatherWood(3)
            } else if snap.tables_placed == 0 {
                CrafterSubgoal::PlaceTable
            } else {
                CrafterSubgoal::CraftWoodPickaxe
            }
        }
        CrafterTask::StonePickaxe => {
            if snap.tables_placed == 0 && snap.inventory.wood < 4 {
                CrafterSubgoal::GatherWood(4)
            } else if snap.tables_placed == 0 {
                CrafterSubgoal::PlaceTable
            } else if snap.inventory.wood_pickaxe == 0
                && snap.inventory.stone_pickaxe == 0
                && snap.inventory.iron_pickaxe == 0
            {
                CrafterSubgoal::CraftWoodPickaxe
            } else if snap.inventory.stone < 1 {
                CrafterSubgoal::GatherStone(1)
            } else {
                CrafterSubgoal::CraftStonePickaxe
            }
        }
        CrafterTask::IronPickaxe => {
            if snap.tables_placed == 0 && snap.inventory.wood < 5 {
                CrafterSubgoal::GatherWood(5)
            } else if snap.tables_placed == 0 {
                CrafterSubgoal::PlaceTable
            } else if snap.inventory.wood_pickaxe == 0
                && snap.inventory.stone_pickaxe == 0
                && snap.inventory.iron_pickaxe == 0
            {
                CrafterSubgoal::CraftWoodPickaxe
            } else if snap.inventory.stone_pickaxe == 0 && snap.inventory.stone < 5 {
                CrafterSubgoal::GatherStone(5)
            } else if snap.inventory.stone_pickaxe == 0 && snap.inventory.coal < 1 {
                CrafterSubgoal::GatherCoal(1)
            } else if snap.inventory.stone_pickaxe == 0 {
                CrafterSubgoal::CraftStonePickaxe
            } else if snap.inventory.iron < 1 {
                CrafterSubgoal::GatherIron(1)
            } else if snap.furnaces_placed == 0 && snap.inventory.stone < 4 {
                CrafterSubgoal::GatherStone(4)
            } else if snap.furnaces_placed == 0 {
                CrafterSubgoal::PlaceFurnace
            } else {
                CrafterSubgoal::CraftIronPickaxe
            }
        }
        CrafterTask::SurvivalHazard => {
            if snap.tables_placed == 0 && snap.inventory.wood < 3 {
                CrafterSubgoal::GatherWood(3)
            } else if snap.tables_placed == 0 {
                CrafterSubgoal::PlaceTable
            } else if snap.inventory.wood_sword == 0 && snap.inventory.stone_sword == 0 {
                CrafterSubgoal::CraftWoodSword
            } else {
                CrafterSubgoal::DefeatZombie
            }
        }
    }
}

fn path_to_place(
    env: &CrafterEnv,
    place_act: CrafterAction,
    near_table: bool,
    rot: usize,
) -> Vec<CrafterAction> {
    let dirs = dirs_rotated(rot);
    let snap = env.snapshot();
    let (w, h) = (snap.width as isize, snap.height as isize);
    let ok = |x: isize, y: isize| x >= 0 && y >= 0 && x < w && y < h;
    let is_near_table = |px: isize, py: isize| {
        !near_table
            || DIRS.iter().any(|&(tx, ty, _)| {
                let ax = px + tx;
                let ay = py + ty;
                ok(ax, ay) && env.tile_at(ax as u8, ay as u8) == Tile::Table
            })
    };
    let cur_x = isize::from(snap.player_x);
    let cur_y = isize::from(snap.player_y);
    if near_table && is_near_table(cur_x, cur_y) {
        for &(dx, dy, move_act) in &dirs {
            let fx = cur_x + dx;
            let fy = cur_y + dy;
            if env.facing_matches(move_act)
                && ok(fx, fy)
                && env.tile_at(fx as u8, fy as u8).is_placeable()
                && keeps_targets_reachable(env, fx, fy)
            {
                return vec![place_act];
            }
        }
    }
    for min_open in [4usize, 3usize, 1usize] {
        for py in 0..h {
            for px in 0..w {
                if !env.tile_at(px as u8, py as u8).is_walkable() || !is_near_table(px, py) {
                    continue;
                }
                let open = DIRS
                    .iter()
                    .filter(|&&(dx, dy, _)| {
                        ok(px + dx, py + dy)
                            && env.tile_at((px + dx) as u8, (py + dy) as u8).is_walkable()
                    })
                    .count();
                if open < min_open {
                    continue;
                }
                for &(dx, dy, move_act) in &dirs {
                    let (ax, ay, fx, fy) = (px - dx, py - dy, px + dx, py + dy);
                    if ok(ax, ay)
                        && ok(fx, fy)
                        && env.tile_at(ax as u8, ay as u8).is_walkable()
                        && env.tile_at(fx as u8, fy as u8).is_placeable()
                        && keeps_targets_reachable(env, fx, fy)
                        && let Some(mut p) = bfs_path_where_rotated(env, rot, |_, cx, cy| {
                            (cx, cy) == (ax as usize, ay as usize)
                        })
                    {
                        p.push(move_act);
                        p.push(place_act);
                        if p.len() > 4 {
                            p.truncate(4);
                        }
                        return p;
                    }
                }
            }
        }
    }
    Vec::new()
}

fn path_to_craft_iron(env: &CrafterEnv, rot: usize) -> Vec<CrafterAction> {
    let snap = env.snapshot();
    let (w, h) = (snap.width as isize, snap.height as isize);
    let ok = |x: isize, y: isize| x >= 0 && y >= 0 && x < w && y < h;
    let adj_both = |e: &CrafterEnv, px: isize, py: isize| {
        let has_t = DIRS.iter().any(|&(dx, dy, _)| {
            ok(px + dx, py + dy) && e.tile_at((px + dx) as u8, (py + dy) as u8) == Tile::Table
        });
        let has_f = DIRS.iter().any(|&(dx, dy, _)| {
            ok(px + dx, py + dy) && e.tile_at((px + dx) as u8, (py + dy) as u8) == Tile::Furnace
        });
        has_t && has_f
    };
    let (cx0, cy0) = (isize::from(snap.player_x), isize::from(snap.player_y));
    if adj_both(env, cx0, cy0) {
        return vec![CrafterAction::MakeIronPickaxe];
    }
    if let Some(mut p) =
        bfs_path_where_rotated(env, rot, |e, cx, cy| adj_both(e, cx as isize, cy as isize))
    {
        p.push(CrafterAction::MakeIronPickaxe);
        if p.len() > 4 {
            p.truncate(4);
        }
        return p;
    }
    path_to_interact_rotated(env, Tile::Table, CrafterAction::MakeIronPickaxe, rot)
}

#[must_use]
pub fn guided_segment(env: &CrafterEnv, subgoal: CrafterSubgoal) -> Vec<CrafterAction> {
    guided_segment_rotated(env, subgoal, 0)
}

#[must_use]
pub fn guided_segment_rotated(
    env: &CrafterEnv,
    subgoal: CrafterSubgoal,
    rot: usize,
) -> Vec<CrafterAction> {
    match subgoal {
        CrafterSubgoal::GatherWood(_) => {
            path_to_interact_rotated(env, Tile::Tree, CrafterAction::Do, rot)
        }
        CrafterSubgoal::PlaceTable => path_to_place(env, CrafterAction::PlaceTable, false, rot),
        CrafterSubgoal::CraftWoodPickaxe => {
            path_to_interact_rotated(env, Tile::Table, CrafterAction::MakeWoodPickaxe, rot)
        }
        CrafterSubgoal::GatherStone(_) => {
            path_to_interact_rotated(env, Tile::Stone, CrafterAction::Do, rot)
        }
        CrafterSubgoal::GatherCoal(_) => {
            path_to_interact_rotated(env, Tile::Coal, CrafterAction::Do, rot)
        }
        CrafterSubgoal::CraftStonePickaxe => {
            path_to_interact_rotated(env, Tile::Table, CrafterAction::MakeStonePickaxe, rot)
        }
        CrafterSubgoal::GatherIron(_) => {
            path_to_interact_rotated(env, Tile::Iron, CrafterAction::Do, rot)
        }
        CrafterSubgoal::PlaceFurnace => path_to_place(env, CrafterAction::PlaceFurnace, true, rot),
        CrafterSubgoal::CraftIronPickaxe => path_to_craft_iron(env, rot),
        CrafterSubgoal::CraftWoodSword => {
            path_to_interact_rotated(env, Tile::Table, CrafterAction::MakeWoodSword, rot)
        }
        CrafterSubgoal::DefeatZombie => {
            path_to_interact_rotated(env, Tile::Zombie, CrafterAction::Do, rot)
        }
    }
}

/// The teacher's action for this state alone. [`guided_segment_rotated`] plans several moves and
/// means them to be carried out together, so its first move is not a policy: a plan that ends in
/// placing a table never starts with it, and following first moves walks back and forth for ever.
#[must_use]
pub fn teacher_step(
    env: &CrafterEnv,
    subgoal: CrafterSubgoal,
    rot: usize,
) -> Option<CrafterAction> {
    let finish = match subgoal {
        CrafterSubgoal::PlaceTable => Some(CrafterAction::PlaceTable),
        CrafterSubgoal::CraftWoodPickaxe => Some(CrafterAction::MakeWoodPickaxe),
        CrafterSubgoal::CraftStonePickaxe => Some(CrafterAction::MakeStonePickaxe),
        CrafterSubgoal::CraftWoodSword => Some(CrafterAction::MakeWoodSword),
        _ => None,
    };
    // The verifier knows what each action needs; crafting needs a table beside, not in front.
    if let Some(act) = finish
        && env.verify_segment(&[act]).ok
    {
        let snap = env.snapshot();
        let (dx, dy) = snap.facing.delta();
        let front = (
            isize::from(snap.player_x) + isize::from(dx),
            isize::from(snap.player_y) + isize::from(dy),
        );
        if act != CrafterAction::PlaceTable || keeps_targets_reachable(env, front.0, front.1) {
            return Some(act);
        }
    }
    if let Some(&act) = guided_segment_rotated(env, subgoal, rot).first() {
        return Some(act);
    }
    if subgoal != CrafterSubgoal::PlaceFurnace {
        return None;
    }
    furnace_step(env).or_else(|| {
        // Too far to see a way from here: walk up to the table first.
        path_to_interact_rotated(env, Tile::Table, CrafterAction::Noop, rot)
            .first()
            .copied()
    })
}
