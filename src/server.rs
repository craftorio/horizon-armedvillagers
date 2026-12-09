//! The server half of Armed Villagers, written against the new mod API.
//!
//! It runs on the authoritative level (`level_tick_post`, server side only).
//! The retired `.hnmod` reached into `Game`'s private mob list and edited it in
//! place. Here the world is reached through handles, and guard identity is kept
//! on the entity itself as a tag — so it survives a reload and needs no global
//! mutable state in the sandboxed guest.

use mod_api::{
    self, EntityRef, EquipmentSlot, GoalSpec, ItemKey, ItemStack, LivingRef, MobRef, ParticleKey, Registrar,
};
use std::sync::OnceLock;

use crate::config::{self, Settings};
use crate::look;
use crate::rules::{self, Villager};

mod alert;
mod beds;
mod care;
mod combat;
mod door;
mod drops;
mod eat;
pub(crate) mod egg;
mod foes;
mod home;
mod kit;
mod refill;
mod shield;
mod sleep;
mod stuck;
mod walk;

/// Item keys are resolved once at registration, then reused every tick.
static ITEMS: OnceLock<Items> = OnceLock::new();
struct Items {
    shield: ItemKey,
    armour: kit::Pieces,
    heart: ParticleKey,
    bread: mod_api::ItemKey,
}

/// A mob as the grouping rules see it.
#[derive(Clone)]
struct Seen {
    villager: Villager,
    entity: EntityRef,
    guard: bool,
    baby: bool,
    alive: bool,
    /// The village point remembered on the entity as tags `gv:p:`, `gv:q:`, `gv:r:`.
    remembered: Option<[i32; 3]>,
    /// The profession of a grown villager (`minecraft:cleric`...), when it has one.
    profession: Option<String>,
    /// Its village has had guards (`rules::refill::GUARDED_TAG`).
    guarded: bool,
}

fn remembered_key(host: &dyn mod_api::Host, e: EntityRef) -> Option<[i32; 3]> {
    let tags = e.tags(host)?;
    rules::remembered_from_tags(tags.iter().map(String::as_str))
}

/// Take one snapshot of the level's living population through handles.
fn survey(host: &dyn mod_api::ServerHost, level: mod_api::LevelRef) -> Vec<Seen> {
    let Some(entities) = level.all_entities(host) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entities {
        let kind = e.kind(host).map(|k| k.id(host));
        let Some(kind) = kind else { continue };
        if kind != "minecraft:villager" {
            continue;
        }
        let Some(pos) = e.position(host) else { continue };
        let Some(living): Option<LivingRef> = host.living(e) else {
            continue;
        };
        let baby = living.baby(host).unwrap_or(false);
        let alive = living.health(host).unwrap_or(0.0) > 0.0;
        let tags = e.tags(host).unwrap_or_default();
        let guard = tags.iter().any(|t| t == rules::GUARD_TAG);
        let guarded = tags.iter().any(|t| t == rules::refill::GUARDED_TAG);
        // A claimed bed / home / meeting is not exposed as a handle read in the
        // mod API, so villages are found from where villagers stand. The rules'
        // proximity grouping is the same path the original used for hand-built
        // farms, and handles generated villages too (0.7.1, five seeds).
        let key = remembered_key(host, e);
        let villager = Villager { id: e.id(), key, pos };
        let profession = (!baby && alive)
            .then(|| host.merchant(e).and_then(|m| m.profession(host)))
            .flatten();
        out.push(Seen {
            villager,
            entity: e,
            guard,
            baby,
            alive,
            remembered: key,
            profession,
            guarded,
        });
    }
    out
}

/// Give a new guard its kit: armour, weapon, speed, reach, and combat goals.
fn arm(host: &mut dyn mod_api::ServerHost, items: &Items, cfg: &Settings, s: &Seen) {
    let id = s.villager.id;
    let Some(living): Option<LivingRef> = host.living(s.entity) else {
        return;
    };
    kit::wear(host, living, s, &items.armour, &cfg.armour);
    kit::arm_hand(host, living, s, &items.armour, &cfg.weapons);
    if rules::off_hand(id) == Some(rules::SHIELD) && living.equipment(host, EquipmentSlot::OffHand).is_none() {
        let _ = living.set_equipment(host, EquipmentSlot::OffHand, ItemStack::new(items.shield, 1));
    }
    if !eat::eating(id) {
        kit::keep_weapon(host, living, s, &items.armour);
    }
    // the look is marked after the kit, so the client never draws a hand the kit is about to fill
    look::mark::update(host, s.entity, eat::state(id));

    // A guard can see across its village. The modifier is permanent and unique by id, so re-arming never stacks
    // it. The speed, the health and the level's stats are `combat`'s.
    let reach = mod_api::AttributeModifier::new(
        mod_api::Identifier::parse("armed_villagers:reach").unwrap(),
        cfg.params.village_radius,
        mod_api::AttributeOperation::AddValue,
    );
    let _ = living.add_attribute_modifier(
        host,
        "minecraft:follow_range",
        reach,
        mod_api::ModifierLifetime::Permanent,
    );

    let Some(mob): Option<MobRef> = host.mob(s.entity) else {
        return;
    };
    // `add_goal` appends to the selector; it does not replace a goal of the
    // same kind. Adding these every tick would give a loaded village two more
    // goal objects per guard per tick, without bound, so read the selectors
    // back and install only what is missing. A chunk reload rebuilds the
    // selectors, so a reloaded guard reads back missing and is armed again.
    let Some(goals) = mob.goals(host) else { return };
    let Some(targets) = mob.target_goals(host) else { return };
    let goal_ids: Vec<&str> = goals.iter().map(|g| g.id).collect();
    let target_ids: Vec<&str> = targets.iter().map(|g| g.id).collect();
    let missing = rules::missing_goals(&goal_ids, &target_ids);

    if missing.melee {
        let _ = mob.add_goal(
            host,
            1,
            &GoalSpec::MeleeAttack {
                speed: cfg.chase_speed,
                follow_unseen: true,
            },
        );
    }
    if missing.hurt_by_target {
        let _ = mob.add_target_goal(host, 1, &GoalSpec::HurtByTarget { alert: true });
    }
    if missing.old_nearest_target {
        let _ = mob.remove_target_goal(host, rules::NEAREST_TARGET_GOAL);
    }
}

fn remember_village(host: &mut dyn mod_api::ServerHost, e: EntityRef, key: [i32; 3]) {
    // Drop every axis tag the guard already carries, not one sentinel value:
    // a guard that walks between villages would otherwise keep the old
    // coordinates beside the new ones and read back as a mixed key.
    let stale: Vec<String> = e
        .tags(host)
        .unwrap_or_default()
        .into_iter()
        .filter(|t| rules::is_key_tag(t))
        .collect();
    for t in stale {
        let _ = e.remove_tag(host, &t);
    }
    for (prefix, value) in rules::KEY_PREFIXES.into_iter().zip(key) {
        let _ = e.add_tag(host, &format!("{prefix}{value}"));
    }
}

/// One authoritative level tick: keep guards armed, settle babies, count the
/// villages and add the guards they are short of.
pub(crate) fn tick(host: &mut dyn mod_api::ServerHost, level: mod_api::LevelRef) {
    let Some(items) = ITEMS.get() else { return };
    let cfg = config::settings();
    let seen = survey(host, level);

    // Discover guards and re-arm the ones already carrying the marker.
    for s in seen.iter().filter(|s| s.guard && s.alive && !s.baby) {
        arm(host, items, &cfg, s);
    }

    look::mark::clear_hits();

    // A baby born near a guard grows into one.
    let guards_near: Vec<[f64; 3]> = seen
        .iter()
        .filter(|s| s.guard && s.alive)
        .map(|s| s.villager.pos)
        .collect();
    for s in seen.iter().filter(|s| !s.guard && s.baby && s.alive) {
        let near = guards_near
            .iter()
            .any(|p| rules::distance(*p, s.villager.pos) <= cfg.breed_radius);
        if near && !s.entity.tags(host).unwrap_or_default().iter().any(|t| t == "gv:heir") {
            let _ = s.entity.add_tag(host, "gv:heir");
        }
    }
    // It takes up arms only while it has no job: one that found a job site first stays a worker.
    for s in seen.iter().filter(|s| !s.baby && !s.guard && s.alive) {
        if s.entity.tags(host).unwrap_or_default().iter().any(|t| t == "gv:heir") {
            let _ = s.entity.remove_tag(host, "gv:heir");
            let row = [(s.villager.id, s.baby, s.alive, s.profession.as_deref())];
            if !rules::refill::recruits(&row, 1).is_empty() {
                let _ = s.entity.add_tag(host, rules::GUARD_TAG);
                arm(host, items, &cfg, s);
            }
        }
    }

    // Count the villages.
    let regular: Vec<Villager> = seen
        .iter()
        .filter(|s| !s.guard && !s.baby && s.alive)
        .map(|s| s.villager)
        .collect();
    let guards: Vec<Villager> = seen
        .iter()
        .filter(|s| s.guard && !s.baby && s.alive)
        .map(|s| s.villager)
        .collect();
    let villages = rules::group_villages(
        regular,
        guards,
        &|id| seen.iter().find(|s| s.villager.id == id).and_then(|s| s.remembered),
        &cfg.params,
    );

    // A hit on a villager calls the guards; a hurt guard is cared for; each guard keeps to its village, and some keep
    // watch at night.
    let day_time = level.day_time(host);
    let night = home::night(day_time);
    let homes = home::homes(host, level, &seen, &villages, &cfg, day_time);
    sleep::run(host, level, &seen, &homes, &cfg);
    alert::run(host, level, &seen, &cfg);
    care::run(host, level, &seen, &cfg);
    eat::run(host, level, &seen, items, &cfg);
    combat::run(host, level, &seen, &cfg);
    home::run(host, level, &seen, &homes, night, &cfg);
    door::run(host, level, &seen);
    beds::run(host, level, &seen, night.is_some());

    for village in &villages {
        for s in seen
            .iter()
            .filter(|s| village.guards.iter().any(|g| g.id == s.villager.id))
        {
            remember_village(host, s.entity, village.key);
        }
    }

    // a guard with no village near (one from a spawn egg) keeps the spot it first stood on as its home
    for s in seen.iter().filter(|s| s.guard && s.alive && s.remembered.is_none()) {
        if !villages.iter().any(|v| v.guards.iter().any(|g| g.id == s.villager.id)) {
            remember_village(host, s.entity, rules::egg::homeless_key(s.villager.pos));
        }
    }

    refill::run(host, level, &seen, &villages, items, &cfg);
}

/// Resolves the item and particle keys the guards use, once at registration, and notes whether Craftorio Ascension
/// is loaded (guard levels follow its hostile mobs' when `[levels] mode` is `auto`).
pub(crate) fn register(r: &mut dyn Registrar, ascension: bool) {
    combat::set_ascension(ascension);
    let _ = ITEMS.set(Items {
        shield: r.item_key(rules::SHIELD),
        armour: kit::Pieces::register(r),
        heart: r.particle_key("minecraft:heart"),
        bread: r.item_key("minecraft:bread"),
    });
}

/// `living_drops`: bread for a dead guard.
pub(crate) fn guard_drops(host: &mut dyn mod_api::ServerHost, event: &mut mod_api::LivingDropsEvent<'_>) {
    drops::run(host, event);
}

/// `living_incoming_damage`: a guard with a shield may block the hit; a guard's blow gets its bonus and its
/// level's share.
pub(crate) fn guard_blow(event: &mut mod_api::LivingIncomingDamageEvent<'_>) {
    combat::hit(event);
}

/// `living_shield_block`: a guard's shield blocks the hit `guard_blow` chose.
pub(crate) fn guard_shield(event: &mut mod_api::LivingShieldBlockEvent<'_>) {
    shield::block(event);
}

/// `living_damage_post`: queues a hit for the alert of the next level tick.
pub(crate) fn record_hit(event: &mod_api::LivingDamagePostEvent<'_>) {
    alert::record(event);
}

/// `can_continue_sleeping`: whether a guard may go on sleeping.
pub(crate) fn may_continue_sleeping(event: &mut mod_api::CanContinueSleepingEvent<'_>) -> Option<bool> {
    sleep::may_continue(event)
}
