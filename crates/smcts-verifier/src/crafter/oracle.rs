use super::{
    CrafterAction, CrafterEnv, CrafterTask, CrafterViolation, Direction, SegmentCheck,
    SegmentViolation, Tile,
};
use std::collections::BTreeSet;

impl CrafterEnv {
    fn collect_action_violations(&self, action: CrafterAction, out: &mut Vec<CrafterViolation>) {
        if !self.alive {
            out.push(CrafterViolation::VitalsDepleted);
            return;
        }
        match action {
            CrafterAction::Noop | CrafterAction::Sleep => {}
            CrafterAction::MoveLeft
            | CrafterAction::MoveRight
            | CrafterAction::MoveUp
            | CrafterAction::MoveDown => {
                let dir = match action {
                    CrafterAction::MoveLeft => Direction::Left,
                    CrafterAction::MoveRight => Direction::Right,
                    CrafterAction::MoveUp => Direction::Up,
                    _ => Direction::Down,
                };
                let (dx, dy) = dir.delta();
                let nx = i16::from(self.player_x) + i16::from(dx);
                let ny = i16::from(self.player_y) + i16::from(dy);
                if nx < 0
                    || ny < 0
                    || nx >= i16::from(self.config.width)
                    || ny >= i16::from(self.config.height)
                {
                    out.push(CrafterViolation::BlockedTerrain);
                } else {
                    let tile = self.tile_at(nx as u8, ny as u8);
                    if matches!(tile, Tile::Lava | Tile::Zombie) {
                        out.push(CrafterViolation::HazardCollision);
                    } else if !tile.is_walkable() {
                        out.push(CrafterViolation::BlockedTerrain);
                    }
                }
            }
            CrafterAction::Do => match self.front_coords() {
                None => out.push(CrafterViolation::BlockedTerrain),
                Some((fx, fy)) => match self.tile_at(fx, fy) {
                    Tile::Stone | Tile::Coal if !self.has_wood_pickaxe_tier() => {
                        out.push(CrafterViolation::MissingWoodPickaxe);
                    }
                    Tile::Iron if !self.has_stone_pickaxe_tier() => {
                        out.push(CrafterViolation::MissingStonePickaxe);
                    }
                    Tile::Lava => out.push(CrafterViolation::HazardCollision),
                    Tile::Tree
                    | Tile::Stone
                    | Tile::Coal
                    | Tile::Iron
                    | Tile::Water
                    | Tile::Plant
                    | Tile::Zombie
                    | Tile::Table
                    | Tile::Furnace => {}
                    _ => out.push(CrafterViolation::BlockedTerrain),
                },
            },
            CrafterAction::PlaceTable => {
                if self.inventory.wood < 2 {
                    out.push(CrafterViolation::LowResource);
                }
                match self.front_coords() {
                    Some((fx, fy)) if self.tile_at(fx, fy).is_placeable() => {}
                    Some((fx, fy)) if matches!(self.tile_at(fx, fy), Tile::Lava | Tile::Zombie) => {
                        out.push(CrafterViolation::HazardCollision);
                    }
                    _ => out.push(CrafterViolation::BlockedTerrain),
                }
            }
            CrafterAction::PlaceFurnace => {
                if self.inventory.stone < 4 {
                    out.push(CrafterViolation::LowResource);
                }
                match self.front_coords() {
                    Some((fx, fy)) if self.tile_at(fx, fy).is_placeable() => {}
                    _ => out.push(CrafterViolation::BlockedTerrain),
                }
            }
            CrafterAction::PlaceStone => {
                if self.inventory.stone < 1 {
                    out.push(CrafterViolation::LowResource);
                }
                match self.front_coords() {
                    Some((fx, fy))
                        if matches!(
                            self.tile_at(fx, fy),
                            Tile::Grass | Tile::Sand | Tile::Path | Tile::Water | Tile::Lava
                        ) => {}
                    _ => out.push(CrafterViolation::BlockedTerrain),
                }
            }
            CrafterAction::PlacePlant => {
                if self.inventory.sapling < 1 {
                    out.push(CrafterViolation::LowResource);
                }
                match self.front_coords() {
                    Some((fx, fy)) if self.tile_at(fx, fy) == Tile::Grass => {}
                    _ => out.push(CrafterViolation::BlockedTerrain),
                }
            }
            CrafterAction::MakeWoodPickaxe | CrafterAction::MakeWoodSword => {
                if !self.adjacent_has(Tile::Table) {
                    out.push(CrafterViolation::MissingTable);
                }
                if self.inventory.wood < 1 {
                    out.push(CrafterViolation::LowResource);
                }
            }
            CrafterAction::MakeStonePickaxe | CrafterAction::MakeStoneSword => {
                if !self.adjacent_has(Tile::Table) {
                    out.push(CrafterViolation::MissingTable);
                }
                if self.inventory.wood < 1 || self.inventory.stone < 1 {
                    out.push(CrafterViolation::LowResource);
                }
            }
            CrafterAction::MakeIronPickaxe | CrafterAction::MakeIronSword => {
                if !self.adjacent_has(Tile::Table) {
                    out.push(CrafterViolation::MissingTable);
                }
                if !self.adjacent_has(Tile::Furnace) {
                    out.push(CrafterViolation::MissingFurnace);
                }
                if self.inventory.wood < 1 || self.inventory.coal < 1 || self.inventory.iron < 1 {
                    out.push(CrafterViolation::LowResource);
                }
            }
        }
    }

    #[must_use]
    pub fn task_progress_pct(&self) -> u8 {
        if self.is_task_solved() {
            return 100;
        }
        match self.config.task {
            CrafterTask::GatherWood => self.inventory.wood.min(2) * 45,
            CrafterTask::WoodTable => self.inventory.wood.min(2) * 40,
            CrafterTask::WoodPickaxe => {
                self.inventory.wood.min(3) * 15 + if self.tables_placed > 0 { 45 } else { 0 }
            }
            CrafterTask::StonePickaxe => {
                let mut s = 0u8;
                if self.tables_placed > 0 {
                    s += 30;
                }
                if self.inventory.wood_pickaxe > 0 {
                    s += 35;
                }
                if self.inventory.stone > 0 {
                    s += 20;
                }
                s
            }
            CrafterTask::IronPickaxe => {
                let mut s = 0u8;
                if self.tables_placed > 0 {
                    s += 15;
                }
                if self.inventory.wood_pickaxe > 0 {
                    s += 15;
                }
                if self.inventory.stone_pickaxe > 0 {
                    s += 25;
                }
                if self.furnaces_placed > 0 {
                    s += 20;
                }
                if self.inventory.iron > 0 && self.inventory.coal > 0 {
                    s += 15;
                }
                s
            }
            CrafterTask::SurvivalHazard => {
                let mut s = 0u8;
                if self.tables_placed > 0 {
                    s += 30;
                }
                if self.inventory.wood_sword > 0 || self.inventory.stone_sword > 0 {
                    s += 35;
                }
                if self.zombies_defeated > 0 {
                    s += 35;
                }
                s
            }
        }
    }

    #[must_use]
    pub fn verify_segment(&self, actions: &[CrafterAction]) -> SegmentCheck {
        let mut sim = self.clone();
        let mut violations = Vec::new();
        let mut violation_atoms = BTreeSet::new();
        let mut step_buf = Vec::new();
        for (step_index, &action) in actions.iter().enumerate() {
            step_buf.clear();
            sim.collect_action_violations(action, &mut step_buf);
            for &v in &step_buf {
                violations.push(SegmentViolation {
                    step_index,
                    action,
                    violation: v,
                });
                violation_atoms.insert(v);
            }
            let _ = sim.step(action);
        }
        SegmentCheck {
            ok: violations.is_empty(),
            violations,
            violation_atoms,
            final_snapshot: sim.snapshot(),
        }
    }
}
