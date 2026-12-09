//! A guard eats bread when its rest starts (`rules::eat`): the vanilla use of the item, as a witch drinks.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{EquipmentSlot, Hand, ItemStack, LevelRef, LivingRef, ServerHost};

use super::{Items, Seen, care, kit};
use crate::config::Settings;
use crate::rules::care::rest_amount;
use crate::rules::eat::{self, Meal};

/// The guards eating now (since when), and when each last ate, by entity id.
#[derive(Default)]
struct Meals {
    eating: HashMap<u32, i64>,
    last: HashMap<u32, i64>,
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

/// Ends a meal: the use is let go and the weapon goes back at once.
fn end(host: &mut dyn ServerHost, living: LivingRef, s: &Seen, items: &Items) {
    let _ = living.release_using_item(host);
    with(|m| m.eating.remove(&s.villager.id));
    kit::keep_weapon(host, living, s, &items.armour);
}

/// One tick of the level's guards: meals go on, end or begin.
pub fn run(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen], items: &Items, cfg: &Settings) {
    let Some(now) = level.game_time(host) else { return };
    let guards: Vec<&Seen> = seen.iter().filter(|s| s.guard && s.alive && !s.baby).collect();
    with(|m| {
        m.eating.retain(|id, _| guards.iter().any(|g| g.villager.id == *id));
    });
    for s in guards {
        let id = s.villager.id;
        let Some(living) = host.living(s.entity) else { continue };
        let last_hurt = care::last_hurt(level, id);
        if let Some(started) = with(|m| m.eating.get(&id).copied()).flatten() {
            match eat::meal(started, now, last_hurt) {
                Meal::Eating => {}
                Meal::Stopped => end(host, living, s, items),
                Meal::Done => {
                    if let Some(max) = living.max_health(host) {
                        let _ = living.heal(host, rest_amount(cfg.eat_heal, max, cfg.max_health));
                    }
                    with(|m| m.last.insert(id, now));
                    end(host, living, s, items);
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
            with(|m| m.eating.insert(id, now));
        } else {
            kit::keep_weapon(host, living, s, &items.armour);
        }
    }
}
