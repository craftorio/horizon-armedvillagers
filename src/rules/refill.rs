//! New guards for a village that lacks some, as pure rules. The villagers the mod meets for the first time bring
//! their guards at once (one for every three, rounded up): a new village, or villagers that come into a village
//! as its chunks load. Once a village has guards its villagers carry the mark [`GUARDED_TAG`], and a guard it loses
//! comes back one at a time, one every `every` ticks, and only while no hostile mob is near: guards come back over
//! time, never in the middle of a fight (the owner, 2026-12-08). Before, a dead guard was replaced on the next tick.
//!
//! The count follows the living villagers that are not guards: one guard for every three, at most
//! `max_per_village`; a village with no living villagers gets none. A new guard is a grown villager of the village
//! without a job (no profession, or a nitwit) when there is one, so the village does not grow; else a new villager
//! steps out beside the villagers. A villager with a job never becomes a guard (the owner, 2026-12-09, option 1).

use super::{Params, guards_for};

/// The tag of a villager whose village has had guards.
pub const GUARDED_TAG: &str = "gv:guarded";

/// The professions of a villager that may become a guard: none yet, or a nitwit.
const FREE: [&str; 2] = ["minecraft:none", "minecraft:nitwit"];

/// Whether a villager may become a guard: grown up, alive, and without a job.
pub fn candidate(baby: bool, alive: bool, profession: Option<&str>) -> bool {
    !baby && alive && profession.is_none_or(|p| FREE.contains(&p))
}

/// The villagers that become guards, at most `n`, from `(id, baby, alive, profession)`: only [`candidate`]s, a
/// nitwit first, then the lowest id, so the choice does not depend on the order of the entities.
pub fn recruits(people: &[(u32, bool, bool, Option<&str>)], n: usize) -> Vec<u32> {
    let mut free: Vec<_> = people
        .iter()
        .filter(|(_, baby, alive, job)| candidate(*baby, *alive, *job))
        .collect();
    free.sort_by_key(|(id, _, _, job)| (*job != Some("minecraft:nitwit"), *id));
    free.into_iter().take(n).map(|(id, ..)| *id).collect()
}

/// The guards a village gets now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Due {
    /// How many new guards it gets now.
    pub count: usize,
    /// The tick the village's timer counts from after this one.
    pub start: i64,
}

/// How many new guards a village gets now.
///
/// `missing` is how many guards it lacks; `fresh` is how many of them its unmarked villagers bring (the guards of
/// villagers met for the first time: they come at once); `last` is when the village last got a guard (None when
/// the mod has not seen the village since the game started: the timer starts now, so a restart does not bring
/// guards back at once); `danger` is true while a hostile mob is near. Past those, one guard every `every` ticks.
pub fn due(missing: usize, fresh: usize, last: Option<i64>, now: i64, every: u32, danger: bool) -> Due {
    let start = last.unwrap_or(now);
    if missing == 0 {
        return Due { count: 0, start: now };
    }
    let fresh = fresh.min(missing);
    if missing == fresh {
        return Due {
            count: fresh,
            start: now,
        };
    }
    if danger || now - start < i64::from(every) {
        return Due { count: fresh, start };
    }
    Due {
        count: fresh + 1,
        start: now,
    }
}

/// How `count` new guards are made in a village of `regular` living villagers (not guards) and `guards` guards,
/// `free` of the villagers without a job: `(armed, spawned)`. Villagers without a job are armed first; each one
/// armed leaves the village a villager fewer, so only as many are armed as keep the guards within the count of
/// the villagers left, and the rest are spawned.
pub fn plan(regular: usize, guards: usize, free: usize, count: usize, p: &Params) -> (usize, usize) {
    let target = |armed: usize| guards_for(regular - armed, p);
    let mut armed = 0;
    while armed < free.min(count) && guards + armed < target(armed + 1) {
        armed += 1;
    }
    let spawned = count.min(target(armed).saturating_sub(guards)).saturating_sub(armed);
    (armed, spawned)
}

#[cfg(test)]
#[path = "refill/tests.rs"]
mod tests;
