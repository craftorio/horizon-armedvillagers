//! Sleep and danger. Guards sleep at night as villagers do, but a hostile mob near a guard or its village wakes
//! it and keeps it awake, and it goes to fight. The rules are in `rules::sleep`; this file reads the world.
//!
//! Every half second the level is scanned for hostile mobs. A guard in danger that sleeps is woken with
//! `living_stop_sleeping` and given the nearest hostile as its target. A guard on watch tonight (`Home::watch`:
//! at most `[sleep] max_sleeping_share` of a village's guards sleep) is woken the same way, and patrols. The guards
//! in danger or on watch are kept in a set, and the `can_continue_sleeping` hook answers `Some(false)` for them, so
//! a guard the villager brain lays down again is woken again at once. Any other guard is left to the brain: the
//! hook answers nothing.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use mod_api::{CanContinueSleepingEvent, LevelRef, LivingRef, ServerHost};

use super::Seen;
use super::home::Home;
use crate::config::Settings;
use crate::rules::sleep;

/// The UUIDs of the guards in danger, for each level.
static ALERT: Mutex<Option<HashMap<LevelRef, HashSet<u128>>>> = Mutex::new(None);

fn set_danger(level: LevelRef, ids: HashSet<u128>) {
    if let Ok(mut all) = ALERT.lock() {
        all.get_or_insert_with(HashMap::new).insert(level, ids);
    }
}

/// The hook: a guard in danger may not go on sleeping. For anyone else nothing is said.
pub fn may_continue(event: &CanContinueSleepingEvent<'_>) -> Option<bool> {
    if event.kind != "minecraft:villager" {
        return None;
    }
    let all = ALERT.lock().ok()?;
    all.as_ref()?
        .values()
        .any(|ids| ids.contains(&event.entity))
        .then_some(false)
}

/// A hostile mob: where it is, and its living handle to target.
struct Hostile {
    pos: [f64; 3],
    living: LivingRef,
}

fn hostiles(host: &dyn ServerHost, level: LevelRef, species: &[String]) -> Vec<Hostile> {
    let Some(entities) = level.all_entities(host) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entities {
        let Some(kind) = e.kind(host).map(|k| k.id(host)) else {
            continue;
        };
        if !species.contains(&kind) {
            continue;
        }
        let (Some(pos), Some(living)) = (e.position(host), host.living(e)) else {
            continue;
        };
        if living.health(host).unwrap_or(0.0) > 0.0 {
            out.push(Hostile { pos, living });
        }
    }
    out
}

/// Wakes the sleeping guards that are in danger, and remembers which guards are.
pub fn run(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen], homes: &HashMap<u32, Home>, cfg: &Settings) {
    let Some(now) = level.game_time(host) else { return };
    // The whole round runs on one tick in ten, so the brain is not woken against every tick.
    if now % sleep::LOOK_EVERY != 0 {
        return;
    }
    let guards: Vec<&Seen> = seen.iter().filter(|s| s.guard && s.alive && !s.baby).collect();
    if guards.is_empty() {
        set_danger(level, HashSet::new());
        return;
    }
    let foes = hostiles(host, level, &cfg.hostile_species);
    let foe_pos: Vec<[f64; 3]> = foes.iter().map(|h| h.pos).collect();
    let mut in_danger = HashSet::new();
    for guard in guards {
        let at = guard.villager.pos;
        let village: Vec<[f64; 3]> = seen
            .iter()
            .filter(|s| !s.guard && s.alive && !s.baby)
            .map(|s| s.villager.pos)
            .filter(|p| crate::rules::distance(*p, at) <= cfg.params.village_radius)
            .collect();
        let near = sleep::nearest_danger(at, &village, &foe_pos, cfg.wake_radius);
        let watch = homes.get(&guard.villager.id).is_some_and(|h| h.watch);
        if near.is_none() && !watch {
            continue;
        }
        if let Some(uuid) = guard.entity.uuid(host) {
            in_danger.insert(uuid);
        }
        let Some(living) = host.living(guard.entity) else {
            continue;
        };
        if living.is_sleeping(host).unwrap_or(false) {
            wake(host, guard);
            if let (Some(near), Some(mob)) = (near, host.mob(guard.entity)) {
                let _ = mob.set_target(host, Some(foes[near].living));
            }
        }
    }
    set_danger(level, in_danger);
}

/// Stands a guard up when it sleeps.
pub fn wake(host: &mut dyn ServerHost, guard: &Seen) {
    if let Some(living) = host.living(guard.entity)
        && living.is_sleeping(host).unwrap_or(false)
    {
        let _ = living.stop_sleeping(host);
    }
}
