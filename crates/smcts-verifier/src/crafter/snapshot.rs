use super::{CrafterEnv, CrafterSnapshot, Tile};

impl CrafterEnv {
    #[must_use]
    pub fn snapshot(&self) -> CrafterSnapshot {
        let mut local_patch = [Tile::Boundary; 25];
        for dy in -2i16..=2 {
            for dx in -2i16..=2 {
                let gx = i16::from(self.player_x) + dx;
                let gy = i16::from(self.player_y) + dy;
                let slot = ((dy + 2) * 5 + (dx + 2)) as usize;
                if gx >= 0
                    && gy >= 0
                    && gx < i16::from(self.config.width)
                    && gy < i16::from(self.config.height)
                {
                    local_patch[slot] = self.tile_at(gx as u8, gy as u8);
                }
            }
        }
        let mut nearest_tree = None;
        let mut nearest_stone = None;
        let mut nearest_coal = None;
        let mut nearest_iron = None;
        let mut nearest_water = None;
        let mut nearest_table = None;
        let mut nearest_furnace = None;
        let mut nearest_hazard = None;

        for y in 0..self.config.height {
            for x in 0..self.config.width {
                let tile = self.tile_at(x, y);
                let delta = (
                    (i16::from(x) - i16::from(self.player_x)).clamp(-127, 127) as i8,
                    (i16::from(y) - i16::from(self.player_y)).clamp(-127, 127) as i8,
                );
                let dist =
                    u16::from(x.abs_diff(self.player_x)) + u16::from(y.abs_diff(self.player_y));
                let upd = |slot: &mut Option<(i8, i8)>| {
                    let replace = match *slot {
                        None => true,
                        Some((bx, by)) => {
                            dist < u16::from(bx.unsigned_abs()) + u16::from(by.unsigned_abs())
                        }
                    };
                    if replace {
                        *slot = Some(delta);
                    }
                };
                match tile {
                    Tile::Tree => upd(&mut nearest_tree),
                    Tile::Stone => upd(&mut nearest_stone),
                    Tile::Coal => upd(&mut nearest_coal),
                    Tile::Iron => upd(&mut nearest_iron),
                    Tile::Water => upd(&mut nearest_water),
                    Tile::Table => upd(&mut nearest_table),
                    Tile::Furnace => upd(&mut nearest_furnace),
                    Tile::Lava | Tile::Zombie => upd(&mut nearest_hazard),
                    _ => {}
                }
            }
        }

        CrafterSnapshot {
            width: self.config.width,
            height: self.config.height,
            player_x: self.player_x,
            player_y: self.player_y,
            facing: self.facing,
            step: self.step_count,
            max_steps: self.config.max_steps,
            task: self.config.task,
            solved: self.is_task_solved(),
            alive: self.alive,
            task_progress_pct: self.task_progress_pct(),
            local_patch,
            nearest_tree,
            nearest_stone,
            nearest_coal,
            nearest_iron,
            nearest_water,
            nearest_table,
            nearest_furnace,
            nearest_hazard,
            inventory: self.inventory,
            vitals: self.vitals,
            tables_placed: self.tables_placed,
            furnaces_placed: self.furnaces_placed,
            zombies_defeated: self.zombies_defeated,
        }
    }
}
