//! Making room for a furnace. Beside some tables no tile has the straight run-up that
//! `path_to_place` needs, so the teacher used to stand still. This searches real moves, including
//! digging a block out of the way, on copies of the world.

use smcts_verifier::{CrafterAction, CrafterEnv, CrafterViolation, Tile};
use std::collections::{BTreeSet, VecDeque};

/// Far enough to dig out one block from anywhere next to the table's surroundings.
const MAX_DEPTH: usize = 9;

const MOVES: [CrafterAction; 6] = [
    CrafterAction::PlaceFurnace,
    CrafterAction::Do,
    CrafterAction::MoveLeft,
    CrafterAction::MoveRight,
    CrafterAction::MoveUp,
    CrafterAction::MoveDown,
];

/// First action of a shortest way to put a furnace beside the table, or `None` if none is near.
/// Each step shortens the way by one, so following it afresh every step still arrives.
#[must_use]
pub fn furnace_step(env: &CrafterEnv) -> Option<CrafterAction> {
    let placed = env.snapshot().furnaces_placed;
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::from([(env.clone(), None, 0usize)]);
    while let Some((here, first, depth)) = queue.pop_front() {
        if depth == MAX_DEPTH {
            continue;
        }
        for act in MOVES {
            let mut next = here.clone();
            let out = next.step(act);
            let snap = next.snapshot();
            if !out.alive || out.primary_violation == Some(CrafterViolation::HazardCollision) {
                continue;
            }
            let first = first.or(Some(act));
            // The rules allow a furnace anywhere, but crafting needs both within reach at once.
            if snap.furnaces_placed > placed && !beside_table(&next) {
                continue;
            }
            if snap.furnaces_placed > placed {
                return first;
            }
            let Some((tx, ty)) = snap.nearest_table else {
                continue;
            };
            // Digging must leave the stone the furnace costs, and the way back to the table plus
            // the placing itself must fit in the moves that are left.
            let away = usize::from(tx.unsigned_abs()) + usize::from(ty.unsigned_abs());
            if snap.inventory.stone < 4 || away + depth + 1 > MAX_DEPTH {
                continue;
            }
            let bag = snap.inventory;
            let key = (snap.player_x, snap.player_y, snap.facing as u8);
            let dug = (bag.stone, bag.coal, bag.iron, bag.wood, bag.sapling);
            if seen.insert((key, dug)) {
                queue.push_back((next, first, depth + 1));
            }
        }
    }
    None
}

/// Whether a table stands next to the player, given the 5 x 5 view around them.
fn beside_table(env: &CrafterEnv) -> bool {
    let patch = env.snapshot().local_patch;
    [7usize, 11, 13, 17]
        .iter()
        .any(|&i| patch[i] == Tile::Table)
}
