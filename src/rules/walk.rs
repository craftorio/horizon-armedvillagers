//! The guard's own paths (the owner, 2026-12-09): never a step down of more than one block, so a guard does not
//! jump into a trench or a pit on its way. Vanilla's paths drop up to three blocks and the mod API cannot change
//! that, so the mod finds the path (A* over the blocks, `rules::pen` tells where a guard can stand) and gives it to
//! the guard's navigation.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// The steps tried from a cell to its neighbour: one block up, level, one down.
pub const STEPS: [i32; 3] = [1, 0, -1];
/// How many cells a search may look at before it gives up.
pub const LIMIT: usize = 600;

/// Whether `cell` is near enough `goal` to stop there: within one block across and two up or down.
fn arrived(cell: [i32; 3], goal: [i32; 3]) -> bool {
    (cell[0] - goal[0]).abs() + (cell[2] - goal[2]).abs() <= 1 && (cell[1] - goal[1]).abs() <= 2
}

fn guess(cell: [i32; 3], goal: [i32; 3]) -> u32 {
    (cell[0] - goal[0]).unsigned_abs() + (cell[2] - goal[2]).unsigned_abs()
}

/// A path from `start` to `goal` (both included as cells, start first) over ground where `stand` is true, with no
/// step up or down of more than one block; None when there is none within [`LIMIT`] cells.
pub fn path(start: [i32; 3], goal: [i32; 3], stand: &mut dyn FnMut([i32; 3]) -> bool) -> Option<Vec<[i32; 3]>> {
    let mut from: HashMap<[i32; 3], [i32; 3]> = HashMap::from([(start, start)]);
    let mut cost: HashMap<[i32; 3], u32> = HashMap::from([(start, 0)]);
    let mut todo = BinaryHeap::from([Reverse((guess(start, goal), start))]);
    while let Some(Reverse((_, cell))) = todo.pop() {
        if arrived(cell, goal) {
            let mut out = vec![cell];
            let mut at = cell;
            while at != start {
                at = from[&at];
                out.push(at);
            }
            out.reverse();
            return Some(out);
        }
        if from.len() > LIMIT {
            return None;
        }
        let c = cost[&cell] + 1;
        for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let [x, y, z] = cell;
            let Some(next) = STEPS.iter().map(|dy| [x + dx, y + dy, z + dz]).find(|p| stand(*p)) else {
                continue;
            };
            if cost.get(&next).is_none_or(|old| c < *old) {
                cost.insert(next, c);
                from.insert(next, cell);
                todo.push(Reverse((c + guess(next, goal), next)));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat field at y 64 with a trench at x 5..=6, `depth` deep, from z -`len` to `len`.
    fn field(depth: i32, len: i32) -> impl FnMut([i32; 3]) -> bool {
        move |[x, y, z]| {
            if (5..=6).contains(&x) && z.abs() <= len {
                y == 64 - depth
            } else {
                y == 64
            }
        }
    }

    #[test]
    fn a_guard_walks_straight_over_flat_ground() {
        let p = path([0, 64, 0], [10, 64, 0], &mut field(0, 0)).unwrap();
        assert_eq!(p.first(), Some(&[0, 64, 0]));
        assert_eq!(p.len(), 10);
    }

    #[test]
    fn a_trench_two_deep_is_not_jumped_into() {
        // a long trench: no way round within the limit
        assert_eq!(path([0, 64, 0], [10, 64, 0], &mut field(2, 1000)), None);
        // a short one: the guard walks round it, never below 64
        let p = path([0, 64, 0], [10, 64, 0], &mut field(3, 3)).unwrap();
        assert!(p.iter().all(|c| c[1] == 64));
    }

    #[test]
    fn a_step_one_block_down_and_up_is_walked() {
        let p = path([0, 64, 0], [10, 64, 0], &mut field(1, 1000)).unwrap();
        assert!(p.iter().any(|c| c[1] == 63));
    }
}
