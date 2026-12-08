//! The alert: a villager hurt by a mob or a player calls the guards of its village to attack the attacker.
//!
//! `living_damage_post` only listens (its level host cannot write), so each hit is queued there and answered by
//! the next level tick, which has a writable host. Used: `living_damage_post` for the hit (victim, the damage
//! source's causing entity), `mob_set_target` for the call. A villager is not brain-backed in this engine, so its
//! target is writable. A hit on an iron golem calls the guards the same way. A sleeping guard is woken before it
//! gets the target. A guard that is hit calls its mates itself (`HurtByTarget { alert: true }`).

use std::sync::Mutex;

use mod_api::{LevelRef, LivingDamagePostEvent, ServerHost};

use super::Seen;
use crate::config::Settings;
use crate::rules::care;

/// A queued hit.
#[derive(Clone, Copy, Debug)]
struct Hit {
    victim: u32,
    attacker: u32,
    /// Level ticks it has waited, for a victim that another level owns.
    age: u8,
}

/// Hits that waited this many level ticks without their victim showing up are dropped.
const MAX_AGE: u8 = 10;

static HITS: Mutex<Vec<Hit>> = Mutex::new(Vec::new());

/// Queues a hit that took health, for the next level tick.
pub fn record(event: &LivingDamagePostEvent<'_>) {
    // any damage counts, with or without an attacker (a fall, fire): a hurt guard's rest starts over
    let attacker = u32::try_from(event.source.causing).unwrap_or(0);
    if event.container.health_damage() <= 0.0 {
        return;
    }
    let Ok(victim) = u32::try_from(event.entity) else {
        return;
    };
    if victim == attacker || !matches!(event.kind, "minecraft:villager" | "minecraft:iron_golem") {
        return;
    }
    if let Ok(mut hits) = HITS.lock() {
        hits.push(Hit {
            victim,
            attacker,
            age: 0,
        });
    }
}

/// Answers the queued hits whose victim is in `seen`: calls the guards near it, and marks a hurt guard so its rest
/// starts over.
pub fn run(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen], cfg: &Settings) {
    let hits: Vec<Hit> = match HITS.lock() {
        Ok(mut hits) => std::mem::take(&mut *hits),
        Err(_) => return,
    };
    if hits.is_empty() {
        return;
    }
    let now = level.game_time(host).unwrap_or(0);
    let mut later = Vec::new();
    for hit in hits {
        if let Some(at) = golem_position(host, level, hit.victim) {
            if hit.attacker != 0 {
                call_guards(host, seen, at, hit.attacker, cfg);
            }
            continue;
        }
        let Some(victim) = seen.iter().find(|s| s.villager.id == hit.victim) else {
            if hit.age < MAX_AGE {
                later.push(Hit {
                    age: hit.age + 1,
                    ..hit
                });
            }
            continue;
        };
        if victim.guard {
            super::care::hurt(level, hit.victim, now);
            continue;
        }
        if hit.attacker == 0 {
            continue;
        }
        call_guards(host, seen, victim.villager.pos, hit.attacker, cfg);
    }
    if let Ok(mut hits) = HITS.lock() {
        later.append(&mut hits);
        *hits = later;
    }
}

fn call_guards(host: &mut dyn ServerHost, seen: &[Seen], at: [f64; 3], attacker: u32, cfg: &Settings) {
    // A villager or a guard hitting a villager is not an enemy to hunt.
    if seen.iter().any(|s| s.villager.id == attacker) {
        return;
    }
    let Some(attacker) = host.entity(attacker) else {
        return;
    };
    let Some(target) = host.living(attacker) else {
        return;
    };
    let guards: Vec<(u32, [f64; 3])> = seen
        .iter()
        .filter(|s| s.guard && s.alive && !s.baby)
        .map(|s| (s.villager.id, s.villager.pos))
        .collect();
    for id in care::alerted(at, &guards, cfg.alert_range) {
        let Some(guard) = seen.iter().find(|s| s.villager.id == id) else {
            continue;
        };
        super::sleep::wake(host, guard);
        if let Some(mob) = host.mob(guard.entity) {
            let _ = mob.set_target(host, Some(target));
        }
    }
}

/// Where the iron golem `id` of this level stands, when `id` is one.
fn golem_position(host: &dyn ServerHost, level: LevelRef, id: u32) -> Option<[f64; 3]> {
    let e = host.entity(id)?;
    if e.kind(host)?.id(host) != "minecraft:iron_golem" || e.level(host)? != level {
        return None;
    }
    e.position(host)
}
