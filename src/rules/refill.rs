//! New guards for a village that lacks some, as pure rules. The villagers the mod meets for the first time bring
//! their guards at once (one for every three, rounded up): a new village, or villagers that come into a village
//! as its chunks load. Once a village has guards its villagers carry the mark [`GUARDED_TAG`], and a guard it loses
//! comes back one at a time, one every `every` ticks, and only while no hostile mob is near: guards come back over
//! time, never in the middle of a fight (the owner, 2026-12-08). Before, a dead guard was replaced on the next tick.
//!
//! A guard is never made from nothing, and never from a villager with a job: one of the village's living grown
//! villagers without a profession (or a nitwit) takes up arms. A village of workers only, or with no living
//! villagers at all, gets no guards until breeding brings villagers without a job (the owner, 2026-12-09). The
//! count follows the living villagers that are not guards, one guard for every three.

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
    /// Guards for villagers met for the first time: they take up arms at once.
    pub fresh: usize,
    /// Guards in place of lost ones: at most one each time.
    pub convert: usize,
    /// The tick the village's timer counts from after this one.
    pub start: i64,
}

/// How many new guards a village gets now.
///
/// `missing` is how many guards it lacks (from its living villagers that are not guards); `fresh` is how many of
/// them its unmarked villagers bring (the guards of villagers met for the first time); `candidates` is how many of
/// its villagers may become guards (no guard comes without one); `last` is when the village last got a guard (None when the mod has not seen
/// the village since the game started: the timer starts now, so a restart does not bring guards back at once);
/// `danger` is true while a hostile mob is near.
pub fn due(
    missing: usize,
    fresh: usize,
    candidates: usize,
    last: Option<i64>,
    now: i64,
    every: u32,
    danger: bool,
) -> Due {
    let start = last.unwrap_or(now);
    let none = |start| Due {
        fresh: 0,
        convert: 0,
        start,
    };
    if missing == 0 {
        return none(now);
    }
    let fresh = fresh.min(missing).min(candidates);
    if missing == fresh {
        return Due {
            fresh,
            convert: 0,
            start: now,
        };
    }
    let convert = usize::from(candidates > fresh && !danger && now - start >= i64::from(every));
    Due {
        fresh,
        convert,
        start: if convert > 0 { now } else { start },
    }
}

#[cfg(test)]
#[path = "refill/tests.rs"]
mod tests;
