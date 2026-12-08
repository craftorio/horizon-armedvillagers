//! A guard's shield. The engine raises no blocking item for a mob, so a guard's shield did nothing. Here a guard
//! that holds a shield blocks a blow from its front, as a player's raised shield does, except for a moment after its
//! own swing (`rules::combat::SHIELD_OPEN`), when its guard is open. Blows from the side and from behind go through.
//!
//! `living_incoming_damage` sees the victim's facing and decides; `living_shield_block`, which follows it in the same
//! hit, makes the block (the engine then stops the damage, wears the shield and plays its sound).

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, Ordering};

use mod_api::LevelRef;

use crate::rules::combat;

/// The game time of the last level tick.
static NOW: AtomicI64 = AtomicI64::new(0);

#[derive(Default)]
struct State {
    /// The guards that hold a shield, by level, as the last level tick saw them.
    holders: HashMap<LevelRef, HashSet<u32>>,
    /// When each guard last swung its sword.
    swings: HashMap<u32, i64>,
    /// The hits the incoming hook decided to block, for the block hook of the same hit.
    pending: HashSet<i32>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    let mut s = STATE.lock().ok()?;
    Some(f(s.get_or_insert_with(State::default)))
}

/// Each level tick: the time, and which guards of `level` hold a shield (`None` turns blocking off there).
pub fn tick(level: LevelRef, now: i64, holders: HashSet<u32>) {
    NOW.store(now, Ordering::Relaxed);
    with(|s| {
        s.holders.insert(level, holders);
        let all: HashSet<u32> = s.holders.values().flatten().copied().collect();
        // forget the swings of guards that no level has any more
        s.swings.retain(|id, _| all.contains(id));
    });
}

/// A guard dealt a blow: its shield is down for a moment.
pub fn swung(id: u32) {
    let now = NOW.load(Ordering::Relaxed);
    with(|s| s.swings.insert(id, now));
}

/// `living_incoming_damage` of a hit on `entity`: a guard with its shield up blocks a blow from its front.
pub fn incoming(entity: i32, event: &mod_api::LivingIncomingDamageEvent<'_>) {
    let Ok(id) = u32::try_from(entity) else { return };
    let Some(from) = event.source.position else { return };
    if event.source.causing <= 0 {
        return;
    }
    let now = NOW.load(Ordering::Relaxed);
    with(|s| {
        let holds = s.holders.values().any(|h| h.contains(&id));
        if holds
            && combat::shield_up(now, s.swings.get(&id).copied())
            && combat::in_front(event.victim.view, event.victim.position, from)
        {
            s.pending.insert(entity);
        } else {
            s.pending.remove(&entity);
        }
    });
}

/// `living_shield_block`: the hit the incoming hook chose is blocked whole.
pub fn block(event: &mut mod_api::LivingShieldBlockEvent<'_>) {
    if with(|s| s.pending.remove(&event.entity)) != Some(true) {
        return;
    }
    event.block.blocked = true;
    event.block.blocked_damage = event.damage;
    event.block.shield_damage = -1;
}
