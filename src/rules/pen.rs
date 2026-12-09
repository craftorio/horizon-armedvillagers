//! Whether a guard is penned in: the ground it can walk to from where it stands (steps up of one block, drops of
//! up to three, no fences or walls, which stand 1.5 high) is closed and small and does not hold the village centre.
//! The mod API has no path check, so the mod walks the blocks itself.

use std::collections::{HashSet, VecDeque};

/// More cells than this and the ground counts as open.
pub const LIMIT: usize = 512;
/// The steps tried from a cell to its neighbour: one block up, level, down to three.
const STEPS: [i32; 5] = [1, 0, -1, -2, -3];

/// The ground walkable from `start`, as far as [`LIMIT`] cells. `stand` tells whether a guard can stand at a block.
/// True for `open` when the walk passed the limit or reached `centre` (a column, any height).
pub fn open(start: [i32; 3], centre: [i32; 2], stand: &mut dyn FnMut([i32; 3]) -> bool) -> bool {
    let mut seen = HashSet::from([start]);
    let mut todo = VecDeque::from([start]);
    while let Some([x, y, z]) = todo.pop_front() {
        if [x, z] == centre || seen.len() > LIMIT {
            return true;
        }
        for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let next = STEPS.iter().map(|dy| [x + dx, y + dy, z + dz]).find(|p| stand(*p));
            if let Some(p) = next
                && seen.insert(p)
            {
                todo.push_back(p);
            }
        }
    }
    false
}

/// Whether a guard can stand at a block: ground below whose top is no higher than a full block (a fence or a wall
/// is not ground to step on) and a free block at its feet and head.
pub fn standable(ground_top: Option<f64>, feet_free: bool, head_free: bool) -> bool {
    ground_top.is_some_and(|t| t > 0.0 && t <= 1.0) && feet_free && head_free
}

/// Whether a block lets a guard through: nothing to bump into (or a wooden door, which villagers open), and no
/// water or lava.
pub fn free(no_collision: bool, id: &str) -> bool {
    let door = id.ends_with("_door") && id != "minecraft:iron_door";
    let fluid = matches!(id, "minecraft:water" | "minecraft:lava" | "minecraft:bubble_column");
    (no_collision || door) && !fluid
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat field at y 64 with a fence ring of `half` around the origin (None: no fence).
    fn field(fence: Option<i32>, gate_open: bool) -> impl FnMut([i32; 3]) -> bool {
        move |[x, y, z]| {
            let on_ring = fence.is_some_and(|h| (x.abs() == h && z.abs() <= h) || (z.abs() == h && x.abs() <= h));
            let gate = gate_open && x == 0 && z == fence.unwrap_or(0);
            y == 64 && (!on_ring || gate)
        }
    }

    #[test]
    fn a_guard_in_a_fenced_pen_is_penned() {
        assert!(!open([0, 64, 0], [30, 30], &mut field(Some(4), false)));
    }

    #[test]
    fn an_open_gate_or_no_fence_lets_it_out() {
        assert!(open([0, 64, 0], [30, 30], &mut field(Some(4), true)));
        assert!(open([0, 64, 0], [30, 30], &mut field(None, false)));
    }

    #[test]
    fn a_pen_around_the_centre_is_the_village_itself() {
        assert!(open([0, 64, 0], [2, 2], &mut field(Some(4), false)));
    }

    #[test]
    fn a_pit_two_blocks_deep_holds_a_guard() {
        // a 3 x 3 pit floor at y 62 in a field at y 64: one step up is not enough
        let mut pit = |[x, y, z]: [i32; 3]| {
            if x.abs() <= 1 && z.abs() <= 1 { y == 62 } else { y == 64 }
        };
        assert!(!open([0, 62, 0], [30, 30], &mut pit));
        // one block deep: it steps out
        let mut step = |[x, y, z]: [i32; 3]| {
            if x.abs() <= 1 && z.abs() <= 1 { y == 63 } else { y == 64 }
        };
        assert!(open([0, 63, 0], [30, 30], &mut step));
    }

    #[test]
    fn ground_feet_and_head() {
        assert!(standable(Some(1.0), true, true));
        assert!(standable(Some(0.5), true, true));
        // on a fence
        assert!(!standable(Some(1.5), true, true));
        assert!(!standable(None, true, true));
        assert!(!standable(Some(1.0), false, true));
        assert!(free(true, "minecraft:short_grass"));
        assert!(free(false, "minecraft:oak_door"));
        assert!(!free(false, "minecraft:iron_door"));
        assert!(!free(false, "minecraft:oak_fence_gate"));
        assert!(!free(true, "minecraft:water"));
    }
}
