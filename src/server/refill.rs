//! New guards for the villages that lack some (`rules::refill`): at once for villagers met for the first time, then
//! one in place of a lost guard every `[guards] refill_seconds` while no hostile mob is near. A grown villager of the
//! village without a job takes up arms when there is one (`rules::refill::plan`); else a new villager steps out where
//! one of the villagers stands. A villager with a job never becomes a guard.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{LevelRef, ServerHost, SpawnReason};

use super::{Items, Seen, arm, home, remember_village};
use crate::config::Settings;
use crate::rules::{self, Village, Villager, refill};

/// When each village of a level last got a guard, by village key.
type Timers = HashMap<[i32; 3], i64>;

/// The timers of each level.
static LAST: Mutex<Option<HashMap<LevelRef, Timers>>> = Mutex::new(None);

pub fn run(
    host: &mut dyn ServerHost,
    level: LevelRef,
    seen: &[Seen],
    villages: &[Village],
    items: &Items,
    cfg: &Settings,
) {
    let Some(now) = level.game_time(host) else { return };
    let last = LAST
        .lock()
        .ok()
        .and_then(|mut l| l.as_mut()?.remove(&level))
        .unwrap_or_default();
    let mut kept = HashMap::new();
    for village in villages {
        let marked = |id: u32| seen.iter().any(|s| s.villager.id == id && s.guarded);
        let unmarked = village.regular.iter().filter(|v| !marked(v.id)).count();
        let fresh = rules::guards_for(unmarked, &cfg.params);
        let danger = home::danger_near(level, village.centre(), cfg.home.radius + cfg.home.margin);
        let missing = village.missing(&cfg.params);
        let people: Vec<&Seen> = village
            .regular
            .iter()
            .filter_map(|v| seen.iter().find(|s| s.villager.id == v.id))
            .collect();
        let rows: Vec<_> = people
            .iter()
            .map(|s| (s.villager.id, s.baby, s.alive, s.profession.as_deref()))
            .collect();
        let free = refill::recruits(&rows, usize::MAX).len();
        let last = last.get(&village.key).copied();
        let due = refill::due(missing, fresh, last, now, cfg.refill, danger);
        kept.insert(village.key, due.start);
        let regular = village.regular.len();
        let (armed, spawned) = refill::plan(regular, village.guards.len(), free, due.count, &cfg.params);
        for id in refill::recruits(&rows, armed) {
            if let Some(s) = people.iter().find(|s| s.villager.id == id) {
                convert(host, village, s, items, cfg);
            }
        }
        for n in 0..spawned {
            spawn(host, level, village, n, items, cfg);
        }
        let count = armed + spawned;
        // the villagers of a village with guards carry the mark, so a village that loses them all waits
        if count > 0 || !village.guards.is_empty() {
            for v in village.regular.iter().filter(|v| !marked(v.id)) {
                if let Some(s) = seen.iter().find(|s| s.villager.id == v.id) {
                    let _ = s.entity.add_tag(host, refill::GUARDED_TAG);
                }
            }
        }
    }
    if let Ok(mut l) = LAST.lock() {
        l.get_or_insert_with(HashMap::new).insert(level, kept);
    }
}

/// A villager without a job of `village` becomes a guard.
fn convert(host: &mut dyn ServerHost, village: &Village, s: &Seen, items: &Items, cfg: &Settings) {
    let _ = s.entity.add_tag(host, rules::GUARD_TAG);
    remember_village(host, s.entity, village.key);
    let guard = Seen {
        guard: true,
        remembered: Some(village.key),
        ..s.clone()
    };
    arm(host, items, cfg, &guard);
}

/// A new villager steps out where one of the village's villagers stands, and is armed.
fn spawn(host: &mut dyn ServerHost, level: LevelRef, village: &Village, n: usize, items: &Items, cfg: &Settings) {
    let pos = rules::spawn_point(village, n);
    let Some(e) = level.spawn_mob(host, "minecraft:villager", pos, SpawnReason::Event) else {
        return;
    };
    let _ = e.add_tag(host, rules::GUARD_TAG);
    remember_village(host, e, village.key);
    let s = Seen {
        villager: Villager {
            id: e.id(),
            key: Some(village.key),
            pos,
        },
        entity: e,
        guard: true,
        baby: false,
        alive: true,
        remembered: Some(village.key),
        profession: None,
        guarded: false,
    };
    arm(host, items, cfg, &s);
}
