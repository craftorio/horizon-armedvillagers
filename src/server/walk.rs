//! Walks a guard on a path of the mod's own (`rules::walk`): no step down of more than one block.

use std::collections::HashMap;

use mod_api::{PathNode, ServerHost};

use super::Seen;
use super::stuck::stand;
use crate::rules::walk;

/// A path is searched again after this many ticks, or when its goal moved.
const FRESH: i64 = 20;

/// A path being walked: its goal, its cells and when it was found.
#[derive(Clone, Debug, Default)]
pub struct Route {
    goal: [i32; 3],
    cells: Vec<[i32; 3]>,
    at: i64,
}

fn block(p: [f64; 3]) -> [i32; 3] {
    [p[0].floor() as i32, (p[1] + 0.01).floor() as i32, p[2].floor() as i32]
}

/// Sends the guard toward `goal` on a path with no big drop. False when there is no such path (and the guard is
/// stopped): the goal is across a trench, in a pit or past the search's reach.
pub fn go(
    host: &mut dyn ServerHost,
    guard: &Seen,
    route: &mut Option<Route>,
    goal: [f64; 3],
    speed: f64,
    now: i64,
) -> bool {
    let (e, pos) = (guard.entity, guard.villager.pos);
    let (Some(level), Some(mob)) = (e.level(host), host.mob(e)) else {
        return false;
    };
    let g = block(goal);
    let moved = |r: &Route| (r.goal[0] - g[0]).abs() + (r.goal[2] - g[2]).abs() > 1 || (r.goal[1] - g[1]).abs() > 1;
    if route.as_ref().is_none_or(|r| moved(r) || now - r.at >= FRESH) {
        let mut cache = HashMap::new();
        let found = walk::path(block(pos), g, &mut |p| stand(host, level, &mut cache, p));
        *route = found.map(|cells| Route {
            goal: g,
            cells,
            at: now,
        });
    }
    let Some(r) = route.as_mut() else {
        let _ = mob.stop(host);
        return false;
    };
    // the cells already walked are dropped: those up to the one nearest the guard
    let near = |c: &[i32; 3]| (f64::from(c[0]) + 0.5 - pos[0]).hypot(f64::from(c[2]) + 0.5 - pos[2]);
    if let Some(i) = (0..r.cells.len()).min_by(|a, b| near(&r.cells[*a]).total_cmp(&near(&r.cells[*b]))) {
        r.cells.drain(..i);
    }
    let nodes: Vec<PathNode> = r
        .cells
        .iter()
        .map(|c| PathNode {
            x: f64::from(c[0]) + 0.5,
            y: f64::from(c[1]),
            z: f64::from(c[2]) + 0.5,
        })
        .collect();
    if nodes.len() > 1 {
        let _ = mob.move_to_path(host, nodes, speed);
    }
    true
}
