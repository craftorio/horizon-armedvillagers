//! A guard eats bread when its rest starts (`rules::eat`): the vanilla use of the item, as a witch drinks. The use of
//! an item on a mob makes no sound, so the meal plays vanilla's eating sound itself, as `Consumable` does for a
//! player. Its clients see the meal on the guard's mark (`look::mark::Eat`) and make the crumbs (`look::crumbs`).

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use mod_api::{EntityRef, EquipmentSlot, Hand, ItemStack, LevelRef, LivingRef, ServerHost};

use super::{Items, Seen, care, kit};
use crate::config::Settings;
use crate::look::mark::Eat;
use crate::rules::care::rest_amount;
use crate::rules::eat::{self, Meal};

/// The eating sound of vanilla's food.
const SOUND: &str = "minecraft:entity.generic.eat";

/// The guards eating now (since when), when each last ate, and the ones whose last meal a hit stopped, by entity id.
#[derive(Default)]
struct Meals {
    eating: HashMap<u32, i64>,
    last: HashMap<u32, i64>,
    stopped: HashSet<u32>,
}

static MEALS: Mutex<Option<Meals>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut Meals) -> T) -> Option<T> {
    let mut m = MEALS.lock().ok()?;
    Some(f(m.get_or_insert_with(Meals::default)))
}

/// Whether guard `id` is eating: its main hand holds the bread, not its weapon.
pub fn eating(id: u32) -> bool {
    with(|m| m.eating.contains_key(&id)).unwrap_or(false)
}

/// Guard `id`'s meal for its mark.
pub fn state(id: u32) -> Eat {
    with(|m| {
        if m.eating.contains_key(&id) {
            Eat::Eating
        } else if m.stopped.contains(&id) {
            Eat::Stopped
        } else {
            Eat::None
        }
    })
    .unwrap_or_default()
}

/// Ends a meal, `stopped` by a hit or eaten: the use is let go and the weapon goes back at once.
fn end(host: &mut dyn ServerHost, living: LivingRef, s: &Seen, items: &Items, stopped: bool) {
    let _ = living.release_using_item(host);
    with(|m| {
        m.eating.remove(&s.villager.id);
        if stopped {
            m.stopped.insert(s.villager.id);
        }
    });
    kit::keep_weapon(host, living, s, &items.armour);
}

/// The eating sound of guard `e` at `now`.
fn chew(host: &mut dyn ServerHost, e: EntityRef, now: i64) {
    let mut rng = eat::Rng::new(u64::from(e.id()) << 32 ^ now as u64);
    let (volume, pitch) = eat::sound(&mut rng);
    let _ = e.play_sound(host, SOUND, volume, pitch);
}

/// One tick of the level's guards: meals go on, end or begin.
pub fn run(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen], items: &Items, cfg: &Settings) {
    let Some(now) = level.game_time(host) else { return };
    let guards: Vec<&Seen> = seen.iter().filter(|s| s.guard && s.alive && !s.baby).collect();
    with(|m| {
        m.eating.retain(|id, _| guards.iter().any(|g| g.villager.id == *id));
        m.stopped.retain(|id| guards.iter().any(|g| g.villager.id == *id));
    });
    for s in guards {
        let id = s.villager.id;
        let Some(living) = host.living(s.entity) else { continue };
        let last_hurt = care::last_hurt(level, id);
        if let Some(started) = with(|m| m.eating.get(&id).copied()).flatten() {
            match eat::meal(started, now, last_hurt) {
                Meal::Eating if eat::beat(now - started) => {
                    chew(host, s.entity, now);
                }
                Meal::Eating => {}
                Meal::Stopped => end(host, living, s, items, true),
                Meal::Done => {
                    if let Some(max) = living.max_health(host) {
                        let _ = living.heal(host, rest_amount(cfg.eat_heal, max, cfg.max_health));
                    }
                    with(|m| m.last.insert(id, now));
                    chew(host, s.entity, now);
                    end(host, living, s, items, false);
                }
            }
            continue;
        }
        let (Some(health), Some(max)) = (living.health(host), living.max_health(host)) else {
            continue;
        };
        let last_eat = with(|m| m.last.get(&id).copied()).flatten();
        let heal = rest_amount(cfg.eat_heal, max, cfg.max_health);
        let rest_after = i64::from(cfg.care.rest_after);
        if living.is_sleeping(host).unwrap_or(false)
            || !eat::starts(
                health,
                max,
                heal,
                last_hurt,
                rest_after,
                last_eat,
                cfg.eat_cooldown,
                now,
            )
        {
            continue;
        }
        let _ = living.set_equipment(host, EquipmentSlot::MainHand, ItemStack::new(items.bread, 1));
        if living.start_using_item(host, Hand::Main) {
            with(|m| {
                m.eating.insert(id, now);
                m.stopped.remove(&id);
            });
        } else {
            kit::keep_weapon(host, living, s, &items.armour);
        }
    }
}
