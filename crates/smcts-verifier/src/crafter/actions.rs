use super::{CrafterEnv, CrafterViolation, Tile};

impl CrafterEnv {
    pub(crate) fn exec_place_table(
        &mut self,
        succeeded: &mut bool,
        violation: &mut Option<CrafterViolation>,
    ) {
        if self.inventory.wood < 2 {
            *violation = Some(CrafterViolation::LowResource);
        } else if let Some((fx, fy)) = self.front_coords()
            && self.tile_at(fx, fy).is_placeable()
        {
            self.inventory.wood -= 2;
            self.set_tile(fx, fy, Tile::Table);
            self.tables_placed = self.tables_placed.saturating_add(1);
            *succeeded = true;
        } else {
            *violation = Some(CrafterViolation::BlockedTerrain);
        }
    }

    pub(crate) fn exec_place_furnace(
        &mut self,
        succeeded: &mut bool,
        violation: &mut Option<CrafterViolation>,
    ) {
        if self.inventory.stone < 4 {
            *violation = Some(CrafterViolation::LowResource);
        } else if let Some((fx, fy)) = self.front_coords()
            && self.tile_at(fx, fy).is_placeable()
        {
            self.inventory.stone -= 4;
            self.set_tile(fx, fy, Tile::Furnace);
            self.furnaces_placed = self.furnaces_placed.saturating_add(1);
            *succeeded = true;
        } else {
            *violation = Some(CrafterViolation::BlockedTerrain);
        }
    }

    pub(crate) fn exec_place_stone(
        &mut self,
        succeeded: &mut bool,
        violation: &mut Option<CrafterViolation>,
    ) {
        if self.inventory.stone < 1 {
            *violation = Some(CrafterViolation::LowResource);
        } else if let Some((fx, fy)) = self.front_coords() {
            let t = self.tile_at(fx, fy);
            if matches!(
                t,
                Tile::Grass | Tile::Sand | Tile::Path | Tile::Water | Tile::Lava
            ) {
                self.inventory.stone -= 1;
                let next = if matches!(t, Tile::Water | Tile::Lava) {
                    Tile::Path
                } else {
                    Tile::Stone
                };
                self.set_tile(fx, fy, next);
                *succeeded = true;
            } else {
                *violation = Some(CrafterViolation::BlockedTerrain);
            }
        } else {
            *violation = Some(CrafterViolation::BlockedTerrain);
        }
    }

    pub(crate) fn exec_place_plant(
        &mut self,
        succeeded: &mut bool,
        violation: &mut Option<CrafterViolation>,
    ) {
        if self.inventory.sapling < 1 {
            *violation = Some(CrafterViolation::LowResource);
        } else if let Some((fx, fy)) = self.front_coords()
            && self.tile_at(fx, fy) == Tile::Grass
        {
            self.inventory.sapling -= 1;
            self.set_tile(fx, fy, Tile::Plant);
            *succeeded = true;
        } else {
            *violation = Some(CrafterViolation::BlockedTerrain);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn exec_craft(
        &mut self,
        need_furnace: bool,
        wood_cost: u8,
        stone_cost: u8,
        iron_coal_cost: u8,
        item_kind: u8,
        succeeded: &mut bool,
        violation: &mut Option<CrafterViolation>,
    ) {
        if !self.adjacent_has(Tile::Table) {
            *violation = Some(CrafterViolation::MissingTable);
            return;
        }
        if need_furnace && !self.adjacent_has(Tile::Furnace) {
            *violation = Some(CrafterViolation::MissingFurnace);
            return;
        }
        if self.inventory.wood < wood_cost
            || self.inventory.stone < stone_cost
            || self.inventory.coal < iron_coal_cost
            || self.inventory.iron < iron_coal_cost
        {
            *violation = Some(CrafterViolation::LowResource);
            return;
        }
        self.inventory.wood -= wood_cost;
        self.inventory.stone -= stone_cost;
        self.inventory.coal -= iron_coal_cost;
        self.inventory.iron -= iron_coal_cost;
        match item_kind {
            0 => self.inventory.wood_pickaxe = self.inventory.wood_pickaxe.saturating_add(1),
            1 => self.inventory.stone_pickaxe = self.inventory.stone_pickaxe.saturating_add(1),
            2 => self.inventory.iron_pickaxe = self.inventory.iron_pickaxe.saturating_add(1),
            3 => self.inventory.wood_sword = self.inventory.wood_sword.saturating_add(1),
            4 => self.inventory.stone_sword = self.inventory.stone_sword.saturating_add(1),
            _ => self.inventory.iron_sword = self.inventory.iron_sword.saturating_add(1),
        }
        *succeeded = true;
    }
}
