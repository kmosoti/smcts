use crate::schemas::CrafterSubgoal;
use smcts_verifier::{CrafterAction, CrafterEnv, CrafterSnapshot, CrafterTask, Tile};
use std::collections::VecDeque;

#[must_use]
pub fn next_subgoal(snap: &CrafterSnapshot) -> CrafterSubgoal {
    match snap.task {
        CrafterTask::WoodTable => {
            if snap.inventory.wood < 2 && snap.tables_placed == 0 {
                CrafterSubgoal::GatherWood(2)
            } else {
                CrafterSubgoal::PlaceTable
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

const DIRS: [(isize, isize, CrafterAction); 4] = [
    (-1, 0, CrafterAction::MoveLeft),
    (1, 0, CrafterAction::MoveRight),
    (0, -1, CrafterAction::MoveUp),
    (0, 1, CrafterAction::MoveDown),
];

fn bfs_path_where<F>(env: &CrafterEnv, stop_pred: F) -> Option<Vec<CrafterAction>>
where
    F: Fn(&CrafterEnv, usize, usize) -> bool,
{
    let snap = env.snapshot();
    let (w, h) = (snap.width as usize, snap.height as usize);
    let start = (snap.player_x as usize, snap.player_y as usize);
    let mut visited = vec![false; w * h];
    let mut parent: Vec<Option<(usize, usize, CrafterAction)>> = vec![None; w * h];
    let mut queue = VecDeque::new();
    visited[start.1 * w + start.0] = true;
    queue.push_back(start);

    while let Some((cx, cy)) = queue.pop_front() {
        if stop_pred(env, cx, cy) {
            let mut path = Vec::new();
            let mut cur = (cx, cy);
            while let Some((px, py, act)) = parent[cur.1 * w + cur.0] {
                path.push(act);
                cur = (px, py);
            }
            path.reverse();
            return Some(path);
        }
        for &(dx, dy, act) in &DIRS {
            let (nx, ny) = (cx as isize + dx, cy as isize + dy);
            if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h {
                let (ux, uy) = (nx as usize, ny as usize);
                if !visited[uy * w + ux] && env.tile_at(ux as u8, uy as u8).is_walkable() {
                    visited[uy * w + ux] = true;
                    parent[uy * w + ux] = Some((cx, cy, act));
                    queue.push_back((ux, uy));
                }
            }
        }
    }
    None
}

fn path_to_interact(env: &CrafterEnv, target: Tile, action: CrafterAction) -> Vec<CrafterAction> {
    let snap = env.snapshot();
    let (w, h) = (snap.width as isize, snap.height as isize);
    let ok = |x: isize, y: isize| x >= 0 && y >= 0 && x < w && y < h;
    let (cx0, cy0) = (isize::from(snap.player_x), isize::from(snap.player_y));
    for &(dx, dy, move_act) in &DIRS {
        let (tx, ty) = (cx0 + dx, cy0 + dy);
        if ok(tx, ty) && env.tile_at(tx as u8, ty as u8) == target && env.facing_matches(move_act) {
            return vec![action];
        }
    }
    if let Some(mut p) = bfs_path_where(env, |e, cx, cy| {
        let (bx, by) = (cx as isize, cy as isize);
        DIRS.iter().any(|&(dx, dy, _)| {
            let (ax, ay, tx, ty) = (bx + dx, by + dy, bx + 2 * dx, by + 2 * dy);
            ok(ax, ay)
                && ok(tx, ty)
                && e.tile_at(ax as u8, ay as u8).is_walkable()
                && e.tile_at(tx as u8, ty as u8) == target
        })
    }) {
        let (mut ex, mut ey) = (cx0, cy0);
        for &a in &p {
            let d = match a {
                CrafterAction::MoveLeft => (-1, 0),
                CrafterAction::MoveRight => (1, 0),
                CrafterAction::MoveUp => (0, -1),
                _ => (0, 1),
            };
            ex += d.0;
            ey += d.1;
        }
        if let Some(&(_, _, move_act)) = DIRS.iter().find(|&&(dx, dy, _)| {
            let (ax, ay, tx, ty) = (ex + dx, ey + dy, ex + 2 * dx, ey + 2 * dy);
            ok(ax, ay)
                && ok(tx, ty)
                && env.tile_at(ax as u8, ay as u8).is_walkable()
                && env.tile_at(tx as u8, ty as u8) == target
        }) {
            p.push(move_act);
            p.push(action);
            if p.len() > 4 {
                p.truncate(4);
            }
            return p;
        }
    }
    let mut seq = bfs_path_where(env, |e, cx, cy| {
        DIRS.iter().any(|&(dx, dy, _)| {
            let (nx, ny) = (cx as isize + dx, cy as isize + dy);
            ok(nx, ny) && e.tile_at(nx as u8, ny as u8) == target
        })
    })
    .unwrap_or_default();
    if seq.is_empty() {
        for &(dx, dy, move_act) in &DIRS {
            let (tx, ty) = (cx0 + dx, cy0 + dy);
            if ok(tx, ty) && env.tile_at(tx as u8, ty as u8) == target {
                if !env.facing_matches(move_act) {
                    seq.push(move_act);
                }
                seq.push(action);
                return seq;
            }
        }
    }
    if seq.len() > 4 {
        seq.truncate(4);
    }
    seq
}

fn path_to_place(
    env: &CrafterEnv,
    place_act: CrafterAction,
    near_table: bool,
) -> Vec<CrafterAction> {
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
        for &(dx, dy, move_act) in &DIRS {
            let fx = cur_x + dx;
            let fy = cur_y + dy;
            if env.facing_matches(move_act)
                && ok(fx, fy)
                && env.tile_at(fx as u8, fy as u8).is_placeable()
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
                for &(dx, dy, move_act) in &DIRS {
                    let (ax, ay, fx, fy) = (px - dx, py - dy, px + dx, py + dy);
                    if ok(ax, ay)
                        && ok(fx, fy)
                        && env.tile_at(ax as u8, ay as u8).is_walkable()
                        && env.tile_at(fx as u8, fy as u8).is_placeable()
                        && let Some(mut p) =
                            bfs_path_where(env, |_, cx, cy| (cx, cy) == (ax as usize, ay as usize))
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
    vec![place_act]
}

fn path_to_craft_iron(env: &CrafterEnv) -> Vec<CrafterAction> {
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
    if let Some(mut p) = bfs_path_where(env, |e, cx, cy| adj_both(e, cx as isize, cy as isize)) {
        p.push(CrafterAction::MakeIronPickaxe);
        if p.len() > 4 {
            p.truncate(4);
        }
        return p;
    }
    path_to_interact(env, Tile::Table, CrafterAction::MakeIronPickaxe)
}

#[must_use]
pub fn guided_segment(env: &CrafterEnv, subgoal: CrafterSubgoal) -> Vec<CrafterAction> {
    match subgoal {
        CrafterSubgoal::GatherWood(_) => path_to_interact(env, Tile::Tree, CrafterAction::Do),
        CrafterSubgoal::PlaceTable => path_to_place(env, CrafterAction::PlaceTable, false),
        CrafterSubgoal::CraftWoodPickaxe => {
            path_to_interact(env, Tile::Table, CrafterAction::MakeWoodPickaxe)
        }
        CrafterSubgoal::GatherStone(_) => path_to_interact(env, Tile::Stone, CrafterAction::Do),
        CrafterSubgoal::GatherCoal(_) => path_to_interact(env, Tile::Coal, CrafterAction::Do),
        CrafterSubgoal::CraftStonePickaxe => {
            path_to_interact(env, Tile::Table, CrafterAction::MakeStonePickaxe)
        }
        CrafterSubgoal::GatherIron(_) => path_to_interact(env, Tile::Iron, CrafterAction::Do),
        CrafterSubgoal::PlaceFurnace => path_to_place(env, CrafterAction::PlaceFurnace, true),
        CrafterSubgoal::CraftIronPickaxe => path_to_craft_iron(env),
        CrafterSubgoal::CraftWoodSword => {
            path_to_interact(env, Tile::Table, CrafterAction::MakeWoodSword)
        }
        CrafterSubgoal::DefeatZombie => path_to_interact(env, Tile::Zombie, CrafterAction::Do),
    }
}
