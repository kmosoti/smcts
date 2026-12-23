use super::{CrafterTask, MAX_GRID_CELLS, MAX_GRID_DIM, MAX_ZOMBIES, Tile};
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ZombieState {
    pub x: u8,
    pub y: u8,
    pub hp: u8,
    pub active: bool,
}

pub struct GeneratedWorld {
    pub width: u8,
    pub height: u8,
    pub spawn_x: u8,
    pub spawn_y: u8,
    pub grid: [Tile; MAX_GRID_CELLS],
    pub zombies: [ZombieState; MAX_ZOMBIES],
}

#[derive(Default)]
pub struct ReachableCounts {
    pub grass: usize,
    pub tree: usize,
    pub stone: usize,
    pub coal: usize,
    pub iron: usize,
    pub water: usize,
    pub plant: usize,
    pub zombie: usize,
}

const NEED_ORDER: [Tile; 6] = [
    Tile::Tree,
    Tile::Stone,
    Tile::Coal,
    Tile::Iron,
    Tile::Water,
    Tile::Zombie,
];

pub fn generate_world(width: u8, height: u8, seed: u64, task: CrafterTask) -> GeneratedWorld {
    let w = width.clamp(8, MAX_GRID_DIM);
    let h = height.clamp(8, MAX_GRID_DIM);
    let (spawn_x, spawn_y) = (w / 2, h / 2);

    let mut grid = [Tile::Grass; MAX_GRID_CELLS];
    let mut zombies = [ZombieState::default(); MAX_ZOMBIES];
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x5EED_CAFE_0001);

    for y in 0..h {
        for x in 0..w {
            let idx = (y as usize) * (w as usize) + (x as usize);
            let dx = x.abs_diff(spawn_x);
            let dy = y.abs_diff(spawn_y);
            if dx <= 1 && dy <= 1 {
                grid[idx] = Tile::Grass;
                continue;
            }
            let r = (rng.next_u32() % 100) as u8;
            grid[idx] = match r {
                0..=51 => Tile::Grass,
                52..=57 => Tile::Sand,
                58..=72 => Tile::Tree,
                73..=83 => Tile::Stone,
                84..=88 => Tile::Coal,
                89..=92 => Tile::Iron,
                93..=95 => Tile::Water,
                96..=97 => Tile::Plant,
                _ => {
                    if task == CrafterTask::SurvivalHazard || (dx + dy > 3) {
                        Tile::Lava
                    } else {
                        Tile::Grass
                    }
                }
            };
        }
    }

    repair_reachability(&mut grid, w, h, spawn_x, spawn_y, task, &mut zombies);

    GeneratedWorld {
        width: w,
        height: h,
        spawn_x,
        spawn_y,
        grid,
        zombies,
    }
}

pub fn bfs_reachable_counts(
    grid: &[Tile; MAX_GRID_CELLS],
    w: u8,
    h: u8,
    start_x: u8,
    start_y: u8,
) -> (ReachableCounts, Vec<usize>, Vec<usize>) {
    let (wu, hu) = (w as usize, h as usize);
    let mut visited = [false; MAX_GRID_CELLS];
    let mut adj_seen = [false; MAX_GRID_CELLS];
    let mut walkable_cells = Vec::new();
    let mut frontier_cells = Vec::new();
    let mut counts = ReachableCounts::default();
    let mut q = VecDeque::new();

    visited[(start_y as usize) * wu + (start_x as usize)] = true;
    q.push_back((start_x, start_y));

    while let Some((cx, cy)) = q.pop_front() {
        let cidx = (cy as usize) * wu + (cx as usize);
        if grid[cidx].is_placeable() {
            counts.grass += 1;
            walkable_cells.push(cidx);
        }
        if grid[cidx] == Tile::Plant {
            counts.plant += 1;
        }
        for (dx, dy) in [(-1i16, 0i16), (1, 0), (0, -1), (0, 1)] {
            let (nx, ny) = (i16::from(cx) + dx, i16::from(cy) + dy);
            if nx < 0 || ny < 0 || nx >= wu as i16 || ny >= hu as i16 {
                continue;
            }
            let (ux, uy) = (nx as usize, ny as usize);
            let nidx = uy * wu + ux;
            let tile = grid[nidx];
            if tile.is_walkable() {
                if !visited[nidx] {
                    visited[nidx] = true;
                    q.push_back((ux as u8, uy as u8));
                }
            } else if !adj_seen[nidx] {
                adj_seen[nidx] = true;
                frontier_cells.push(nidx);
                match tile {
                    Tile::Tree => counts.tree += 1,
                    Tile::Stone => counts.stone += 1,
                    Tile::Coal => counts.coal += 1,
                    Tile::Iron => counts.iron += 1,
                    Tile::Water => counts.water += 1,
                    Tile::Zombie => counts.zombie += 1,
                    _ => {}
                }
            }
        }
    }
    (counts, walkable_cells, frontier_cells)
}

fn target_for_tile(tile: Tile, task: CrafterTask) -> usize {
    match tile {
        Tile::Tree | Tile::Stone => 8,
        Tile::Coal | Tile::Iron => {
            if matches!(task, CrafterTask::IronPickaxe) {
                4
            } else {
                2
            }
        }
        Tile::Water => 3,
        Tile::Zombie if matches!(task, CrafterTask::SurvivalHazard) => 2,
        _ => 0,
    }
}

const fn count_for_tile(c: &ReachableCounts, tile: Tile) -> usize {
    match tile {
        Tile::Tree => c.tree,
        Tile::Stone => c.stone,
        Tile::Coal => c.coal,
        Tile::Iron => c.iron,
        Tile::Water => c.water,
        Tile::Zombie => c.zombie,
        _ => 0,
    }
}

fn preserves_targets(
    cur: &ReachableCounts,
    after: &ReachableCounts,
    placed_tile: Tile,
    task: CrafterTask,
) -> bool {
    after.grass >= 20
        && count_for_tile(after, placed_tile) > count_for_tile(cur, placed_tile)
        && NEED_ORDER.iter().all(|&t| {
            t == placed_tile
                || count_for_tile(after, t) >= count_for_tile(cur, t).min(target_for_tile(t, task))
        })
}

fn clear_box(grid: &mut [Tile; MAX_GRID_CELLS], w: u8, h: u8, sx: u8, sy: u8, radius: u8) {
    let wu = w as usize;
    for y in sy.saturating_sub(radius)..=(sy + radius).min(h - 1) {
        for x in sx.saturating_sub(radius)..=(sx + radius).min(w - 1) {
            let idx = (y as usize) * wu + (x as usize);
            if !grid[idx].is_placeable() {
                grid[idx] = Tile::Grass;
            }
        }
    }
}

fn try_place_missing(
    grid: &mut [Tile; MAX_GRID_CELLS],
    w: u8,
    h: u8,
    sx: u8,
    sy: u8,
    needed_tile: Tile,
    task: CrafterTask,
) -> bool {
    let wu = w as usize;
    let (cur, walkable, frontier) = bfs_reachable_counts(grid, w, h, sx, sy);
    let frontier_pick = frontier
        .iter()
        .copied()
        .find(|&idx| grid[idx] == Tile::Lava)
        .or_else(|| {
            frontier.iter().copied().find(|&idx| {
                let t = grid[idx];
                t != needed_tile && count_for_tile(&cur, t) > target_for_tile(t, task)
            })
        });
    if let Some(idx) = frontier_pick {
        grid[idx] = needed_tile;
        return true;
    }

    for &idx in walkable.iter().rev() {
        let (x, y) = ((idx % wu) as u8, (idx / wu) as u8);
        if x.abs_diff(sx) <= 2 && y.abs_diff(sy) <= 2 {
            continue;
        }
        let prev = grid[idx];
        grid[idx] = needed_tile;
        let (after, _, _) = bfs_reachable_counts(grid, w, h, sx, sy);
        if preserves_targets(&cur, &after, needed_tile, task) {
            return true;
        }
        grid[idx] = prev;
    }
    false
}

fn repair_reachability(
    grid: &mut [Tile; MAX_GRID_CELLS],
    w: u8,
    h: u8,
    sx: u8,
    sy: u8,
    task: CrafterTask,
    zombies: &mut [ZombieState; MAX_ZOMBIES],
) {
    let wu = w as usize;
    clear_box(grid, w, h, sx, sy, 2);

    for &needed_tile in &NEED_ORDER {
        let target = target_for_tile(needed_tile, task);
        if target == 0 {
            continue;
        }
        loop {
            let (cur, _, _) = bfs_reachable_counts(grid, w, h, sx, sy);
            if count_for_tile(&cur, needed_tile) >= target {
                break;
            }
            if !try_place_missing(grid, w, h, sx, sy, needed_tile, task) {
                break;
            }
        }
    }

    // Fallback: expand clearing to 7x7 (when grid allows) and place missing tiles on orthogonal ring.
    if !has_required_reachability(grid, w, h, sx, sy, task) {
        let radius = if w >= 12 && h >= 12 { 3 } else { 2 };
        clear_box(grid, w, h, sx, sy, radius);
        let ring = radius + 1;
        for y in sy.saturating_sub(ring)..=(sy + ring).min(h - 1) {
            for x in sx.saturating_sub(ring)..=(sx + ring).min(w - 1) {
                let (dx, dy) = (x.abs_diff(sx), y.abs_diff(sy));
                if !((dx == ring && dy <= radius) || (dy == ring && dx <= radius)) {
                    continue;
                }
                let (cur, _, _) = bfs_reachable_counts(grid, w, h, sx, sy);
                let Some(&missing) = NEED_ORDER
                    .iter()
                    .find(|&&t| count_for_tile(&cur, t) < target_for_tile(t, task))
                else {
                    break;
                };
                let idx = (y as usize) * wu + (x as usize);
                let prev = grid[idx];
                if prev == missing {
                    continue;
                }
                grid[idx] = missing;
                let (after, _, _) = bfs_reachable_counts(grid, w, h, sx, sy);
                if !preserves_targets(&cur, &after, missing, task) {
                    grid[idx] = prev;
                }
            }
        }
    }

    let mut z_slot = 0usize;
    for (idx, &tile) in grid[..(h as usize) * wu].iter().enumerate() {
        if tile == Tile::Zombie && z_slot < MAX_ZOMBIES {
            let (x, y) = ((idx % wu) as u8, (idx / wu) as u8);
            zombies[z_slot] = ZombieState {
                x,
                y,
                hp: 2,
                active: true,
            };
            z_slot += 1;
        }
    }
}

#[must_use]
pub fn has_required_reachability(
    grid: &[Tile; MAX_GRID_CELLS],
    w: u8,
    h: u8,
    px: u8,
    py: u8,
    task: CrafterTask,
) -> bool {
    let (c, _, _) = bfs_reachable_counts(grid, w, h, px, py);
    let base_ok = c.grass >= 4 && c.water >= 1;
    match task {
        CrafterTask::GatherWood | CrafterTask::WoodTable => base_ok && c.tree >= 2,
        CrafterTask::WoodPickaxe => base_ok && c.tree >= 3,
        CrafterTask::StonePickaxe => base_ok && c.tree >= 4 && c.stone >= 1,
        CrafterTask::IronPickaxe => {
            base_ok && c.tree >= 5 && c.stone >= 5 && c.coal >= 1 && c.iron >= 1
        }
        CrafterTask::SurvivalHazard => base_ok && c.tree >= 3 && c.zombie >= 1,
    }
}
