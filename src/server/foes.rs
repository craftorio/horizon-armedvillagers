//! The mobs guards may fight, found in one scan of the level (`rules::home::stance`): the villager hunters of
//! `[enemies] hunt_species` always, the hostiles of `near_species` near a villager, and any other mob, but those of
//! `never_species`, while it attacks a villager, a guard or a player.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{LevelRef, LivingRef, ServerHost};

use super::Seen;
use crate::config::Settings;
use crate::rules::creeper::{Creeper, SWELL_RANGE};
use crate::rules::distance;
use crate::rules::home::{Aim, Foe, Stance, counts, stance};

/// A mob a guard may fight, from the last scan.
pub struct Hostile {
    pub id: u32,
    pub foe: Foe,
    pub living: LivingRef,
    pub on_ground: bool,
}

/// The creepers of the last scan, by level.
static CREEPERS: Mutex<Option<HashMap<LevelRef, Vec<Creeper>>>> = Mutex::new(None);

/// The creepers of `level` from the last scan.
pub fn creepers(level: LevelRef) -> Vec<Creeper> {
    CREEPERS
        .lock()
        .ok()
        .and_then(|c| c.as_ref()?.get(&level).cloned())
        .unwrap_or_default()
}

/// A creeper of the scan: where it is, and whether its target is near enough for it to swell.
fn creeper(host: &dyn ServerHost, e: mod_api::EntityRef) -> Option<Creeper> {
    let pos = e.position(host)?;
    let target = host
        .mob(e)
        .and_then(|m| m.target(host))
        .and_then(|t| t.entity().position(host));
    Some(Creeper {
        pos,
        swelling: target.is_some_and(|t| distance(t, pos) <= SWELL_RANGE),
    })
}

pub fn scan(host: &dyn ServerHost, level: LevelRef, seen: &[Seen], cfg: &Settings) -> Vec<Hostile> {
    let Some(entities) = level.all_entities(host) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut found = Vec::new();
    for e in entities {
        let Some(kind) = e.kind(host).map(|k| k.id(host)) else {
            continue;
        };
        if kind == "minecraft:creeper" {
            found.extend(creeper(host, e));
            continue;
        }
        let st = stance(&kind, &cfg.hunt_species, &cfg.near_species, &cfg.never_species);
        if st == Stance::Never {
            continue;
        }
        let Some(mob) = host.mob(e) else { continue };
        let aim = mob.target(host).map_or(Aim::Other, |t| {
            let id = t.entity().id();
            match seen.iter().find(|s| s.villager.id == id) {
                Some(s) if s.guard => Aim::Guard,
                Some(_) => Aim::Villager,
                None if t.entity().kind(host).is_some_and(|k| k.id(host) == "minecraft:player") => Aim::Player,
                None => Aim::Other,
            }
        });
        let (Some(pos), Some(living)) = (e.position(host), host.living(e)) else {
            continue;
        };
        let by_villager = st == Stance::Near
            && seen
                .iter()
                .any(|s| !s.guard && s.alive && distance(s.villager.pos, pos) <= cfg.near_villager);
        let Some(neutral) = counts(st, aim, by_villager) else {
            continue;
        };
        if living.health(host).unwrap_or(0.0) <= 0.0 {
            continue;
        }
        out.push(Hostile {
            id: e.id(),
            foe: Foe { pos, aim, neutral },
            living,
            on_ground: e.on_ground(host).unwrap_or(true),
        });
    }
    if let Ok(mut c) = CREEPERS.lock() {
        c.get_or_insert_with(HashMap::new).insert(level, found);
    }
    out
}
