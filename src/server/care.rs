//! Care for a hurt guard: a cleric villager near it heals it (with heart particles), a toolsmith, weaponsmith or
//! armourer near it repairs its gear, and a guard out of combat for a while heals slowly. The rules, the timers and
//! the limits for each day are in `rules::care`; this file only reads who stands near whom and writes the answer.
//!
//! Each guard is looked at once a second (spread over the ticks by its id), and the timers count in ticks.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{EquipmentSlot, LevelRef, LivingRef, ParticleOptions, ServerHost};

use super::{ITEMS, Seen};
use crate::config::Settings;
use crate::rules::care::{self, Ledger, Near};

/// The gear a smith repairs.
const GEAR: [EquipmentSlot; 6] = [
    EquipmentSlot::MainHand,
    EquipmentSlot::OffHand,
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];

/// How often a guard is looked at, in ticks.
const LOOK_EVERY: i64 = 20;

/// One book for each level: the clock of a level is its own.
static LEDGERS: Mutex<Option<HashMap<LevelRef, Ledger>>> = Mutex::new(None);

fn with_ledger<T>(level: LevelRef, f: impl FnOnce(&mut Ledger) -> T) -> Option<T> {
    let mut books = LEDGERS.lock().ok()?;
    Some(f(books.get_or_insert_with(HashMap::new).entry(level).or_default()))
}

/// When guard `id` was last hurt.
pub fn last_hurt(level: LevelRef, id: u32) -> Option<i64> {
    with_ledger(level, |l| l.last_hurt(id)).flatten()
}

/// A guard was hurt at `now`: its rest starts over.
pub fn hurt(level: LevelRef, id: u32, now: i64) {
    with_ledger(level, |l| l.hurt(id, now));
}

/// Looks at each guard of the level and gives it the care it is due.
pub fn run(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen], cfg: &Settings) {
    let Some(now) = level.game_time(host) else { return };
    let guards: Vec<&Seen> = seen.iter().filter(|s| s.guard && s.alive && !s.baby).collect();
    let ids: Vec<u32> = guards.iter().map(|s| s.villager.id).collect();
    with_ledger(level, |l| l.retain(&ids));
    for guard in guards {
        if (now + i64::from(guard.villager.id)) % LOOK_EVERY != 0 {
            continue;
        }
        look(host, level, seen, guard, now, cfg);
    }
}

fn near_profession(seen: &[Seen], at: [f64; 3], range: f64, wanted: impl Fn(&str) -> bool) -> bool {
    seen.iter().any(|s| {
        s.alive
            && !s.guard
            && !s.baby
            && s.profession.as_deref().is_some_and(&wanted)
            && crate::rules::distance(s.villager.pos, at) <= range
    })
}

fn look(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen], guard: &Seen, now: i64, cfg: &Settings) {
    let Some(living): Option<LivingRef> = host.living(guard.entity) else {
        return;
    };
    let (Some(health), Some(max)) = (living.health(host), living.max_health(host)) else {
        return;
    };
    let pos = guard.villager.pos;
    let gear_damaged = GEAR
        .iter()
        .any(|slot| living.equipment(host, *slot).is_some_and(|stack| stack.is_damaged()));
    let c = &cfg.care;
    let near = Near {
        hurt: health < max,
        cleric: near_profession(seen, pos, c.cleric_range, |p| p == care::CLERIC),
        smith: near_profession(seen, pos, c.smith_range, care::is_smith),
        gear_damaged,
    };
    if !near.hurt && !near.gear_damaged {
        return;
    }
    let Some(plan) = with_ledger(level, |l| l.plan(guard.villager.id, now, near, c)) else {
        return;
    };
    if plan.is_none() {
        return;
    }
    let Some(items) = ITEMS.get() else { return };
    let rest = care::rest_amount(plan.rest_heal, max, cfg.max_health);
    let heal = plan.cleric_heal + rest;
    if heal > 0.0 {
        let _ = living.heal(host, heal);
    }
    if plan.cleric_heal > 0.0 {
        puff(host, level, pos, ParticleOptions::simple(items.heart), 5);
    }
    if plan.smith_repair > 0 {
        // no green puffs on a guard that is healed or repaired (the owner, 2026-12-09)
        for slot in GEAR {
            if let Some(mut stack) = living.equipment(host, slot).filter(|stack| stack.is_damaged()) {
                stack.set_damage(care::repaired(stack.damage(), plan.smith_repair));
                let _ = living.set_equipment(host, slot, Some(stack));
            }
        }
    }
}

fn puff(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3], options: ParticleOptions, count: i32) {
    level.send_particles(
        host,
        &options,
        None,
        [pos[0], pos[1] + 1.2, pos[2]],
        [0.3, 0.3, 0.3],
        0.02,
        count,
    );
}
