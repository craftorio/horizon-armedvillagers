//! A guard in a fight: its stats, its blow, its job and its chase. The numbers are in `rules::combat`.
//!
//! - **Stats.** The walking speed bonus, the max health and the level's health and armour are set as permanent
//!   modifiers with our ids, written again only when the guard's level or the config changes.
//! - **Blow.** A villager has no attack-damage attribute, so its blow is the sword's damage alone. The hit hook
//!   (`living_incoming_damage`) adds the config's bonus and the level's share to each blow a guard deals.
//! - **No job.** A guard is a nitwit: it never takes a job site, so it never becomes a farmer or a smith, and the
//!   client never draws a profession under the guard look.
//! - **Shield.** `shield`: a guard with a shield blocks blows from its front.
//! - **Chase.** A guard is a villager, and the villager brain flees from a hostile mob near it (its panic
//!   activity) and walks away after each hit. That fights the melee goal, which walks to the target: the guard ran
//!   in circles and was bitten from behind. The level tick runs after the mobs, so a path to the target set here is
//!   the one the guard follows on its next tick, whatever the brain chose.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{AttributeModifier, AttributeOperation, Identifier, LevelRef, ModifierLifetime, ServerHost};

use super::Seen;
use crate::config::Settings;
use crate::rules::combat;

const NITWIT: &str = "minecraft:nitwit";
const SPEED_ID: &str = "armed_villagers:speed";
const LEVEL_ID: &str = "armed_villagers:level";

/// What the hit hook needs of each guard: its blow bonus and its level's share.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Blow {
    bonus: f64,
    level: f64,
}

/// A value for each guard of each level, by entity id.
type ByLevel<T> = HashMap<LevelRef, HashMap<u32, T>>;

/// The guards of each level by entity id, for the hit hook; each level tick replaces its level's.
static BLOWS: Mutex<Option<ByLevel<Blow>>> = Mutex::new(None);

/// What was last written on each guard of each level: its level and the config numbers it used.
static APPLIED: Mutex<Option<ByLevel<[u64; 6]>>> = Mutex::new(None);

/// Whether Craftorio Ascension is loaded, read once at registration.
static ASCENSION: Mutex<bool> = Mutex::new(false);

pub fn set_ascension(loaded: bool) {
    if let Ok(mut a) = ASCENSION.lock() {
        *a = loaded;
    }
}

fn ascension() -> bool {
    ASCENSION.lock().map(|a| *a).unwrap_or(false)
}

/// The hit hook: a guard with a shield may block the hit; a blow a guard deals gets its bonus and its level's share.
pub fn hit(event: &mut mod_api::LivingIncomingDamageEvent<'_>) {
    super::shield::incoming(event.entity, event);
    let Ok(attacker) = u32::try_from(event.source.causing) else {
        return;
    };
    // a melee blow only: the attacker is the direct cause
    if event.source.direct != event.source.causing {
        return;
    }
    let blow = BLOWS
        .lock()
        .ok()
        .and_then(|b| b.as_ref()?.values().find_map(|l| l.get(&attacker).copied()));
    let Some(blow) = blow else {
        return;
    };
    super::shield::swung(attacker);
    let base = event.container.new_damage();
    event
        .container
        .set_new_damage(combat::blow(base, blow.bonus, blow.level));
}

fn modifier(id: &str, amount: f64, operation: AttributeOperation) -> Option<AttributeModifier> {
    Some(AttributeModifier::new(Identifier::parse(id).ok()?, amount, operation))
}

/// Writes `amount` as our modifier `id` on `attribute`, or takes it off for 0.
fn put(
    host: &mut dyn ServerHost,
    living: mod_api::LivingRef,
    attribute: &str,
    id: &str,
    amount: f64,
    op: AttributeOperation,
) {
    if amount == 0.0 {
        if let Ok(id) = Identifier::parse(id) {
            let _ = living.remove_attribute_modifier(host, attribute, &id);
        }
        return;
    }
    if let Some(m) = modifier(id, amount, op) {
        let _ = living.replace_attribute_modifier(host, attribute, m, ModifierLifetime::Permanent);
    }
}

/// Sets the speed, the max health and the level's stats of `guard`, keeping its share of health.
fn stats(host: &mut dyn ServerHost, guard: &Seen, cfg: &Settings, bonus: &combat::LevelBonus) {
    let Some(living) = host.living(guard.entity) else {
        return;
    };
    let (health, old_max) = (living.health(host), living.max_health(host));
    put(
        host,
        living,
        "minecraft:movement_speed",
        SPEED_ID,
        cfg.guard_speed,
        AttributeOperation::AddValue,
    );
    let _ = living.set_attribute_base(host, "minecraft:max_health", cfg.max_health);
    let _ = living.set_attribute_base(host, "minecraft:attack_knockback", cfg.knockback);
    put(
        host,
        living,
        "minecraft:max_health",
        LEVEL_ID,
        bonus.health,
        AttributeOperation::AddMultipliedBase,
    );
    put(
        host,
        living,
        "minecraft:armor",
        LEVEL_ID,
        bonus.armour,
        AttributeOperation::AddValue,
    );
    if let (Some(health), Some(old_max), Some(new_max)) = (health, old_max, living.max_health(host))
        && old_max != new_max
    {
        let _ = living.set_health(host, combat::kept_health(health, old_max, new_max));
    }
}

/// A guard that holds a job (the farm it found) gives it up: it becomes a nitwit.
fn no_job(host: &mut dyn ServerHost, guard: &Seen) {
    let Some(merchant) = host.merchant(guard.entity) else {
        return;
    };
    if merchant.profession(host).as_deref() != Some(NITWIT) {
        let _ = merchant.set_profession(host, NITWIT);
    }
}

/// Runs to the guard's target: the path set here is the one the guard follows next tick.
fn chase(host: &mut dyn ServerHost, guard: &Seen, cfg: &Settings) {
    let Some(mob) = host.mob(guard.entity) else { return };
    if host
        .living(guard.entity)
        .and_then(|l| l.is_sleeping(host))
        .unwrap_or(false)
    {
        return;
    }
    let Some(target) = mob.target(host) else { return };
    if target.health(host).unwrap_or(0.0) <= 0.0 {
        return;
    }
    let Some(at) = target.entity().position(host) else {
        return;
    };
    if crate::rules::distance(at, guard.villager.pos) > cfg.params.village_radius + 16.0 {
        return;
    }
    let _ = mob.move_to(host, at, cfg.chase_speed);
}

/// Whether `guard` holds a shield in its off hand.
fn holds_shield(host: &dyn ServerHost, guard: &Seen) -> bool {
    host.living(guard.entity)
        .and_then(|l| l.equipment(host, mod_api::EquipmentSlot::OffHand))
        .zip(super::ITEMS.get())
        .is_some_and(|(stack, items)| stack.item() == items.shield)
}

/// One level tick for the guards of `level`.
pub fn run(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen], cfg: &Settings) {
    let spawn = level.respawn_data(host).map_or([0.0; 3], |r| r.pos.map(f64::from));
    let on = cfg.levels.mode.on(ascension());
    let numbers = [
        cfg.guard_speed,
        cfg.max_health,
        cfg.knockback,
        cfg.levels.health,
        cfg.levels.armour,
    ]
    .map(f64::to_bits);
    let mut blows = HashMap::new();
    let mut holders = std::collections::HashSet::new();
    let mut applied = APPLIED
        .lock()
        .ok()
        .and_then(|mut a| a.as_mut().and_then(|a| a.remove(&level)))
        .unwrap_or_default();
    let mut kept = HashMap::new();
    for guard in seen.iter().filter(|s| s.guard && s.alive && !s.baby) {
        let lvl = combat::level(guard.villager.pos, spawn, on, &cfg.levels);
        let bonus = combat::bonus(lvl, &cfg.levels);
        let key = [
            u64::from(lvl),
            numbers[0],
            numbers[1],
            numbers[2],
            numbers[3],
            numbers[4],
        ];
        let id = guard.villager.id;
        if applied.remove(&id) != Some(key) {
            stats(host, guard, cfg, &bonus);
        }
        kept.insert(id, key);
        if guard.profession.as_deref() != Some(NITWIT) {
            no_job(host, guard);
        }
        chase(host, guard, cfg);
        if cfg.shield && holds_shield(host, guard) {
            holders.insert(id);
        }
        blows.insert(
            id,
            Blow {
                bonus: cfg.attack_bonus,
                level: bonus.damage,
            },
        );
    }
    super::shield::tick(level, level.game_time(host).unwrap_or(0), holders);
    if let Ok(mut a) = APPLIED.lock() {
        a.get_or_insert_with(HashMap::new).insert(level, kept);
    }
    if let Ok(mut b) = BLOWS.lock() {
        b.get_or_insert_with(HashMap::new).insert(level, blows);
    }
}
