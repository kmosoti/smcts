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

pub fn generate_world(width: u8, height: u8, seed: u64, task: CrafterTask) -> GeneratedWorld {
    let w = width.clamp(8, MAX_GRID_DIM);
    let h = height.clamp(8, MAX_GRID_DIM);
    let spawn_x = w / 2;
    let spawn_y = h / 2;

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

    for d in 0..=2 {
        for &(cx, cy) in &[
            (spawn_x.saturating_sub(d), spawn_y),
            ((spawn_x + d).min(w - 1), spawn_y),
            (spawn_x, spawn_y.saturating_sub(d)),
            (spawn_x, (spawn_y + d).min(h - 1)),
        ] {
            grid[(cy as usize) * (w as usize) + (cx as usize)] = Tile::Grass;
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
    let wu = w as usize;
    let hu = h as usize;
    let mut visited = [false; MAX_GRID_CELLS];
    let mut adj_seen = [false; MAX_GRID_CELLS];
    let mut walkable_cells = Vec::new();
    let mut frontier_cells = Vec::new();
    let mut counts = ReachableCounts::default();
    let mut q = VecDeque::new();

    let start_idx = (start_y as usize) * wu + (start_x as usize);
    visited[start_idx] = true;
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
            let nx = i16::from(cx) + dx;
            let ny = i16::from(cy) + dy;
            if nx < 0 || ny < 0 || nx >= wu as i16 || ny >= hu as i16 {
                continue;
            }
            let ux = nx as usize;
            let uy = ny as usize;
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
        Tile::Tree => 8,
        Tile::Stone => 8,
        Tile::Coal => 4,
        Tile::Iron => 4,
        Tile::Water => 3,
        Tile::Zombie if task == CrafterTask::SurvivalHazard => 2,
        _ => 0,
    }
}

fn count_for_tile(c: &ReachableCounts, tile: Tile) -> usize {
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
    let need_order = [
        Tile::Tree,
        Tile::Stone,
        Tile::Coal,
        Tile::Iron,
        Tile::Water,
        Tile::Zombie,
    ];

    // Ensure a central 5x5 walkable clearing so crafting tables/furnaces always fit.
    for y in sy.saturating_sub(2)..=(sy + 2).min(h - 1) {
        for x in sx.saturating_sub(2)..=(sx + 2).min(w - 1) {
            let idx = (y as usize) * wu + (x as usize);
            if !grid[idx].is_placeable() {
                grid[idx] = Tile::Grass;
            }
        }
    }

    for &needed_tile in &need_order {
        let target = target_for_tile(needed_tile, task);
        if target == 0 {
            continue;
        }
        loop {
            let (cur, walkable, frontier) = bfs_reachable_counts(grid, w, h, sx, sy);
            if count_for_tile(&cur, needed_tile) >= target {
                break;
            }
            // Prefer replacing Lava or surplus frontier tiles (never breaks reachability).
            let frontier_pick = frontier
                .iter()
                .copied()
                .find(|&idx| grid[idx] == Tile::Lava)
                .or_else(|| {
                    frontier.iter().copied().find(|&idx| {
                        let t = grid[idx];
                        let t_target = target_for_tile(t, task);
                        t != needed_tile && count_for_tile(&cur, t) > t_target
                    })
                });
            if let Some(idx) = frontier_pick {
                grid[idx] = needed_tile;
                continue;
            }
            // Fallback: place on an outer walkable cell that keeps all targets intact.
            let mut placed = false;
            for &idx in walkable.iter().rev() {
                let x = (idx % wu) as u8;
                let y = (idx / wu) as u8;
                if x.abs_diff(sx) <= 2 && y.abs_diff(sy) <= 2 {
                    continue;
                }
                let prev = grid[idx];
                grid[idx] = needed_tile;
                let (after, _, _) = bfs_reachable_counts(grid, w, h, sx, sy);
                let safe = after.grass >= 20
                    && need_order.iter().all(|&t| {
                        let before_c = count_for_tile(&cur, t);
                        let after_c = count_for_tile(&after, t);
                        t == needed_tile || after_c >= before_c.min(target_for_tile(t, task))
                    });
                if safe {
                    placed = true;
                    break;
                }
                grid[idx] = prev;
            }
            if !placed {
                break;
            }
        }
    }

    // Final guarantee: place any remaining missing resource on the dx/dy==3 ring around the 5x5 clearing.
    for y in sy.saturating_sub(3)..=(sy + 3).min(h - 1) {
        for x in sx.saturating_sub(3)..=(sx + 3).min(w - 1) {
            if x.abs_diff(sx).max(y.abs_diff(sy)) != 3 {
                continue;
            }
            let (cur, _, _) = bfs_reachable_counts(grid, w, h, sx, sy);
            if let Some(&missing) = need_order
                .iter()
                .find(|&&t| count_for_tile(&cur, t) < target_for_tile(t, task))
            {
                let idx = (y as usize) * wu + (x as usize);
                let cur_t = grid[idx];
                if cur_t.is_walkable()
                    || cur_t == Tile::Lava
                    || count_for_tile(&cur, cur_t) > target_for_tile(cur_t, task)
                {
                    grid[idx] = missing;
                }
            } else {
                break;
            }
        }
    }

    let mut z_slot = 0usize;
    for y in 0..h {
        for x in 0..w {
            let idx = (y as usize) * wu + (x as usize);
            if grid[idx] == Tile::Zombie && z_slot < MAX_ZOMBIES {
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
        CrafterTask::WoodTable => base_ok && c.tree >= 2,
        CrafterTask::StonePickaxe => base_ok && c.tree >= 4 && c.stone >= 1,
        CrafterTask::IronPickaxe => {
            base_ok && c.tree >= 5 && c.stone >= 5 && c.coal >= 1 && c.iron >= 1
        }
        CrafterTask::SurvivalHazard => base_ok && c.tree >= 3 && c.zombie >= 1,
    }
}
