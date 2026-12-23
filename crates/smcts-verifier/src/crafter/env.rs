use super::world::{ZombieState, generate_world, has_required_reachability};
use super::{
    CrafterAction, CrafterConfig, CrafterTask, CrafterViolation, Direction, Inventory,
    MAX_GRID_CELLS, MAX_ZOMBIES, StepOutcome, Tile, Vitals,
};

#[derive(Debug, Clone)]
pub struct CrafterEnv {
    pub(crate) config: CrafterConfig,
    pub(crate) grid: [Tile; MAX_GRID_CELLS],
    pub(crate) zombies: [ZombieState; MAX_ZOMBIES],
    pub(crate) player_x: u8,
    pub(crate) player_y: u8,
    pub(crate) facing: Direction,
    pub(crate) inventory: Inventory,
    pub(crate) vitals: Vitals,
    pub(crate) step_count: u16,
    pub(crate) tables_placed: u16,
    pub(crate) furnaces_placed: u16,
    pub(crate) zombies_defeated: u16,
    pub(crate) alive: bool,
}

impl CrafterEnv {
    #[must_use]
    pub fn new(config: CrafterConfig) -> Self {
        let world = generate_world(config.width, config.height, config.seed, config.task);
        let adjusted_cfg = CrafterConfig {
            width: world.width,
            height: world.height,
            ..config
        };
        Self {
            config: adjusted_cfg,
            grid: world.grid,
            zombies: world.zombies,
            player_x: world.spawn_x,
            player_y: world.spawn_y,
            facing: Direction::Right,
            inventory: Inventory::default(),
            vitals: Vitals::default(),
            step_count: 0,
            tables_placed: 0,
            furnaces_placed: 0,
            zombies_defeated: 0,
            alive: true,
        }
    }

    #[must_use]
    pub const fn config(&self) -> CrafterConfig {
        self.config
    }

    #[must_use]
    pub fn tile_at(&self, x: u8, y: u8) -> Tile {
        if x >= self.config.width || y >= self.config.height {
            return Tile::Boundary;
        }
        self.grid[(y as usize) * (self.config.width as usize) + (x as usize)]
    }

    pub(crate) fn set_tile(&mut self, x: u8, y: u8, tile: Tile) {
        if x < self.config.width && y < self.config.height {
            self.grid[(y as usize) * (self.config.width as usize) + (x as usize)] = tile;
        }
    }

    #[must_use]
    pub fn facing_matches(&self, action: CrafterAction) -> bool {
        matches!(
            (self.facing, action),
            (Direction::Left, CrafterAction::MoveLeft)
                | (Direction::Right, CrafterAction::MoveRight)
                | (Direction::Up, CrafterAction::MoveUp)
                | (Direction::Down, CrafterAction::MoveDown)
        )
    }

    #[must_use]
    pub fn has_reachable_requirements(&self) -> bool {
        has_required_reachability(
            &self.grid,
            self.config.width,
            self.config.height,
            self.player_x,
            self.player_y,
            self.config.task,
        )
    }

    pub(crate) fn front_coords(&self) -> Option<(u8, u8)> {
        let (dx, dy) = self.facing.delta();
        let nx = i16::from(self.player_x) + i16::from(dx);
        let ny = i16::from(self.player_y) + i16::from(dy);
        if nx < 0
            || ny < 0
            || nx >= i16::from(self.config.width)
            || ny >= i16::from(self.config.height)
        {
            None
        } else {
            Some((nx as u8, ny as u8))
        }
    }

    pub(crate) fn adjacent_has(&self, target: Tile) -> bool {
        for dir in [
            Direction::Left,
            Direction::Right,
            Direction::Up,
            Direction::Down,
        ] {
            let (dx, dy) = dir.delta();
            let nx = i16::from(self.player_x) + i16::from(dx);
            let ny = i16::from(self.player_y) + i16::from(dy);
            if nx >= 0
                && ny >= 0
                && nx < i16::from(self.config.width)
                && ny < i16::from(self.config.height)
                && self.tile_at(nx as u8, ny as u8) == target
            {
                return true;
            }
        }
        false
    }

    pub(crate) const fn has_wood_pickaxe_tier(&self) -> bool {
        self.inventory.wood_pickaxe > 0
            || self.inventory.stone_pickaxe > 0
            || self.inventory.iron_pickaxe > 0
    }

    pub(crate) const fn has_stone_pickaxe_tier(&self) -> bool {
        self.inventory.stone_pickaxe > 0 || self.inventory.iron_pickaxe > 0
    }

    pub fn step(&mut self, action: CrafterAction) -> StepOutcome {
        if !self.alive {
            return StepOutcome {
                moved: false,
                action_succeeded: false,
                solved: self.is_task_solved(),
                alive: false,
                primary_violation: Some(CrafterViolation::VitalsDepleted),
            };
        }
        self.step_count = self.step_count.saturating_add(1);
        let mut moved = false;
        let mut succeeded = false;
        let mut violation = None;

        match action {
            CrafterAction::Noop => succeeded = true,
            CrafterAction::Sleep => {
                self.vitals.energy = (self.vitals.energy + 2).min(9);
                succeeded = true;
            }
            CrafterAction::MoveLeft
            | CrafterAction::MoveRight
            | CrafterAction::MoveUp
            | CrafterAction::MoveDown => {
                self.facing = match action {
                    CrafterAction::MoveLeft => Direction::Left,
                    CrafterAction::MoveRight => Direction::Right,
                    CrafterAction::MoveUp => Direction::Up,
                    _ => Direction::Down,
                };
                if let Some((nx, ny)) = self.front_coords() {
                    let tile = self.tile_at(nx, ny);
                    if tile.is_walkable() {
                        self.player_x = nx;
                        self.player_y = ny;
                        moved = true;
                        succeeded = true;
                    } else if matches!(tile, Tile::Lava | Tile::Zombie) {
                        let dmg = if tile == Tile::Lava { 9 } else { 1 };
                        self.vitals.health = self.vitals.health.saturating_sub(dmg);
                        violation = Some(CrafterViolation::HazardCollision);
                    } else {
                        violation = Some(CrafterViolation::BlockedTerrain);
                    }
                } else {
                    violation = Some(CrafterViolation::BlockedTerrain);
                }
            }
            CrafterAction::Do => self.exec_do(&mut succeeded, &mut violation),
            CrafterAction::PlaceTable => self.exec_place_table(&mut succeeded, &mut violation),
            CrafterAction::PlaceFurnace => self.exec_place_furnace(&mut succeeded, &mut violation),
            CrafterAction::PlaceStone => self.exec_place_stone(&mut succeeded, &mut violation),
            CrafterAction::PlacePlant => self.exec_place_plant(&mut succeeded, &mut violation),
            CrafterAction::MakeWoodPickaxe => {
                self.exec_craft(false, 1, 0, 0, 0, &mut succeeded, &mut violation);
            }
            CrafterAction::MakeStonePickaxe => {
                self.exec_craft(false, 1, 1, 0, 1, &mut succeeded, &mut violation);
            }
            CrafterAction::MakeIronPickaxe => {
                self.exec_craft(true, 1, 0, 1, 2, &mut succeeded, &mut violation);
            }
            CrafterAction::MakeWoodSword => {
                self.exec_craft(false, 1, 0, 0, 3, &mut succeeded, &mut violation);
            }
            CrafterAction::MakeStoneSword => {
                self.exec_craft(false, 1, 1, 0, 4, &mut succeeded, &mut violation);
            }
            CrafterAction::MakeIronSword => {
                self.exec_craft(true, 1, 0, 1, 5, &mut succeeded, &mut violation);
            }
        }

        if self.step_count.is_multiple_of(28) {
            self.vitals.food = self.vitals.food.saturating_sub(1);
            self.vitals.drink = self.vitals.drink.saturating_sub(1);
            self.vitals.energy = self.vitals.energy.saturating_sub(1);
        }
        if self.vitals.food == 0 || self.vitals.drink == 0 || self.vitals.energy == 0 {
            self.vitals.health = self.vitals.health.saturating_sub(1);
        }
        if self.vitals.health == 0 {
            self.alive = false;
        }

        StepOutcome {
            moved,
            action_succeeded: succeeded,
            solved: self.is_task_solved(),
            alive: self.alive,
            primary_violation: violation,
        }
    }

    fn exec_do(&mut self, succeeded: &mut bool, violation: &mut Option<CrafterViolation>) {
        let Some((fx, fy)) = self.front_coords() else {
            *violation = Some(CrafterViolation::BlockedTerrain);
            return;
        };
        match self.tile_at(fx, fy) {
            Tile::Tree => {
                self.set_tile(fx, fy, Tile::Grass);
                self.inventory.wood = self.inventory.wood.saturating_add(1);
                self.inventory.sapling = self.inventory.sapling.saturating_add(1);
                *succeeded = true;
            }
            Tile::Stone if self.has_wood_pickaxe_tier() => {
                self.set_tile(fx, fy, Tile::Path);
                self.inventory.stone = self.inventory.stone.saturating_add(1);
                *succeeded = true;
            }
            Tile::Coal if self.has_wood_pickaxe_tier() => {
                self.set_tile(fx, fy, Tile::Path);
                self.inventory.coal = self.inventory.coal.saturating_add(1);
                *succeeded = true;
            }
            Tile::Stone | Tile::Coal => {
                *violation = Some(CrafterViolation::MissingWoodPickaxe);
            }
            Tile::Iron if self.has_stone_pickaxe_tier() => {
                self.set_tile(fx, fy, Tile::Path);
                self.inventory.iron = self.inventory.iron.saturating_add(1);
                *succeeded = true;
            }
            Tile::Iron => *violation = Some(CrafterViolation::MissingStonePickaxe),
            Tile::Water => {
                self.vitals.drink = (self.vitals.drink + 2).min(9);
                *succeeded = true;
            }
            Tile::Plant => {
                self.set_tile(fx, fy, Tile::Grass);
                self.vitals.food = (self.vitals.food + 3).min(9);
                *succeeded = true;
            }
            Tile::Zombie => {
                let dmg = if self.inventory.iron_sword > 0 {
                    4
                } else if self.inventory.stone_sword > 0 {
                    3
                } else if self.inventory.wood_sword > 0 {
                    2
                } else {
                    1
                };
                for z in &mut self.zombies {
                    if z.active && z.x == fx && z.y == fy {
                        z.hp = z.hp.saturating_sub(dmg);
                        if z.hp == 0 {
                            z.active = false;
                            self.set_tile(fx, fy, Tile::Grass);
                            self.zombies_defeated = self.zombies_defeated.saturating_add(1);
                        }
                        break;
                    }
                }
                *succeeded = true;
            }
            Tile::Table | Tile::Furnace => *succeeded = true,
            Tile::Lava => {
                self.vitals.health = self.vitals.health.saturating_sub(3);
                *violation = Some(CrafterViolation::HazardCollision);
            }
            _ => *violation = Some(CrafterViolation::BlockedTerrain),
        }
    }

    #[must_use]
    pub fn is_task_solved(&self) -> bool {
        if !self.alive {
            return false;
        }
        match self.config.task {
            CrafterTask::GatherWood => self.inventory.wood >= 2,
            CrafterTask::WoodTable => self.tables_placed >= 1,
            CrafterTask::WoodPickaxe => self.tables_placed >= 1 && self.inventory.wood_pickaxe >= 1,
            CrafterTask::StonePickaxe => self.inventory.stone_pickaxe >= 1,
            CrafterTask::IronPickaxe => self.inventory.iron_pickaxe >= 1,
            CrafterTask::SurvivalHazard => {
                (self.inventory.wood_sword >= 1 || self.inventory.stone_sword >= 1)
                    && self.zombies_defeated >= 1
            }
        }
    }
}
