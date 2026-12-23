use smcts_verifier::{CrafterAction, CrafterEnv, CrafterTask, Tile};
use std::collections::VecDeque;

pub const DIRS: [(isize, isize, CrafterAction); 4] = [
    (-1, 0, CrafterAction::MoveLeft),
    (1, 0, CrafterAction::MoveRight),
    (0, -1, CrafterAction::MoveUp),
    (0, 1, CrafterAction::MoveDown),
];

#[must_use]
pub const fn dirs_rotated(rot: usize) -> [(isize, isize, CrafterAction); 4] {
    [
        DIRS[rot & 3],
        DIRS[(rot + 1) & 3],
        DIRS[(rot + 2) & 3],
        DIRS[(rot + 3) & 3],
    ]
}

pub fn bfs_path_where<F>(env: &CrafterEnv, stop_pred: F) -> Option<Vec<CrafterAction>>
where
    F: Fn(&CrafterEnv, usize, usize) -> bool,
{
    bfs_path_where_rotated(env, 0, stop_pred)
}

pub fn bfs_path_where_rotated<F>(
    env: &CrafterEnv,
    rot: usize,
    stop_pred: F,
) -> Option<Vec<CrafterAction>>
where
    F: Fn(&CrafterEnv, usize, usize) -> bool,
{
    let dirs = dirs_rotated(rot);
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
        for &(dx, dy, act) in &dirs {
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

#[must_use]
pub fn keeps_targets_reachable(env: &CrafterEnv, block_x: isize, block_y: isize) -> bool {
    let snap = env.snapshot();
    let (w, h) = (snap.width as isize, snap.height as isize);
    let wu = w as usize;
    let hu = h as usize;
    let start = (snap.player_x as isize, snap.player_y as isize);
    if start == (block_x, block_y) {
        return false;
    }

    let mut visited = vec![false; wu * hu];
    let mut seen_adj = vec![false; wu * hu];
    let mut queue = VecDeque::new();
    visited[(start.1 as usize) * wu + (start.0 as usize)] = true;
    queue.push_back(start);

    let (mut walkable, mut trees, mut stones, mut coals, mut irons, mut zombies) =
        (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);

    while let Some((cx, cy)) = queue.pop_front() {
        walkable += 1;
        for &(dx, dy, _) in &DIRS {
            let (nx, ny) = (cx + dx, cy + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                continue;
            }
            let idx = (ny as usize) * wu + (nx as usize);
            if (nx, ny) == (block_x, block_y) {
                continue;
            }
            let tile = env.tile_at(nx as u8, ny as u8);
            if tile.is_walkable() {
                if !visited[idx] {
                    visited[idx] = true;
                    queue.push_back((nx, ny));
                }
            } else if !seen_adj[idx] {
                seen_adj[idx] = true;
                match tile {
                    Tile::Tree => trees += 1,
                    Tile::Stone => stones += 1,
                    Tile::Coal => coals += 1,
                    Tile::Iron => irons += 1,
                    Tile::Zombie => zombies += 1,
                    _ => {}
                }
            }
        }
    }

    if walkable < 4 {
        return false;
    }
    match snap.task {
        CrafterTask::GatherWood | CrafterTask::WoodTable | CrafterTask::WoodPickaxe => true,
        CrafterTask::StonePickaxe => snap.inventory.stone >= 1 || stones >= 1,
        CrafterTask::IronPickaxe => {
            (snap.inventory.stone >= 5 || snap.inventory.stone_pickaxe > 0 || stones >= 1)
                && (snap.inventory.coal >= 1 || snap.inventory.stone_pickaxe > 0 || coals >= 1)
                && (snap.inventory.iron >= 1 || irons >= 1)
        }
        CrafterTask::SurvivalHazard => {
            zombies >= 1 && (snap.inventory.wood >= 3 || snap.tables_placed > 0 || trees >= 1)
        }
    }
}

fn find_safe_approach_rotated(
    env: &CrafterEnv,
    target: Tile,
    action: CrafterAction,
    rot: usize,
) -> Option<Vec<CrafterAction>> {
    let dirs = dirs_rotated(rot);
    let snap = env.snapshot();
    let (w, h) = (snap.width as isize, snap.height as isize);
    let ok = |x: isize, y: isize| x >= 0 && y >= 0 && x < w && y < h;
    let (cx0, cy0) = (isize::from(snap.player_x), isize::from(snap.player_y));

    let mut p = bfs_path_where_rotated(env, rot, |e, cx, cy| {
        let (bx, by) = (cx as isize, cy as isize);
        dirs.iter().any(|&(dx, dy, _)| {
            let (ax, ay, tx, ty) = (bx + dx, by + dy, bx + 2 * dx, by + 2 * dy);
            ok(ax, ay)
                && ok(tx, ty)
                && e.tile_at(ax as u8, ay as u8).is_walkable()
                && e.tile_at(tx as u8, ty as u8) == target
        })
    })?;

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
    let &(_, _, move_act) = dirs.iter().find(|&&(dx, dy, _)| {
        let (ax, ay, tx, ty) = (ex + dx, ey + dy, ex + 2 * dx, ey + 2 * dy);
        ok(ax, ay)
            && ok(tx, ty)
            && env.tile_at(ax as u8, ay as u8).is_walkable()
            && env.tile_at(tx as u8, ty as u8) == target
    })?;
    p.push(move_act);
    p.push(action);
    if p.len() > 4 {
        p.truncate(4);
    }
    Some(p)
}

pub fn path_to_interact(
    env: &CrafterEnv,
    target: Tile,
    action: CrafterAction,
) -> Vec<CrafterAction> {
    path_to_interact_rotated(env, target, action, 0)
}

pub fn path_to_interact_rotated(
    env: &CrafterEnv,
    target: Tile,
    action: CrafterAction,
    rot: usize,
) -> Vec<CrafterAction> {
    let dirs = dirs_rotated(rot);
    let snap = env.snapshot();
    let (w, h) = (snap.width as isize, snap.height as isize);
    let ok = |x: isize, y: isize| x >= 0 && y >= 0 && x < w && y < h;
    let (cx0, cy0) = (isize::from(snap.player_x), isize::from(snap.player_y));

    for &(dx, dy, move_act) in &dirs {
        let (tx, ty) = (cx0 + dx, cy0 + dy);
        if ok(tx, ty) && env.tile_at(tx as u8, ty as u8) == target && env.facing_matches(move_act) {
            return vec![action];
        }
    }

    if let Some(p) = find_safe_approach_rotated(env, target, action, rot) {
        return p;
    }

    if matches!(target, Tile::Zombie | Tile::Lava) {
        // Never move into a hazard to turn; instead clear an adjacent Tree lane if available.
        if let Some(p) = find_safe_approach_rotated(env, Tile::Tree, CrafterAction::Do, rot) {
            return p;
        }
        let mut to_tree = bfs_path_where_rotated(env, rot, |e, cx, cy| {
            dirs.iter().any(|&(dx, dy, _)| {
                let (nx, ny) = (cx as isize + dx, cy as isize + dy);
                ok(nx, ny) && e.tile_at(nx as u8, ny as u8) == Tile::Tree
            })
        })
        .unwrap_or_default();
        if to_tree.len() > 4 {
            to_tree.truncate(4);
        }
        return to_tree;
    }

    let mut seq = bfs_path_where_rotated(env, rot, |e, cx, cy| {
        dirs.iter().any(|&(dx, dy, _)| {
            let (nx, ny) = (cx as isize + dx, cy as isize + dy);
            ok(nx, ny) && e.tile_at(nx as u8, ny as u8) == target
        })
    })
    .unwrap_or_default();
    if seq.is_empty() {
        for &(dx, dy, move_act) in &dirs {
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
