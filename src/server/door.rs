//! Opens the doors on a walking guard's way and closes them behind it (`rules::door`): the brain's
//! `InteractWithDoor` opens doors only on paths it walks itself, never on the ones the mod gives (`move_to` and the
//! mod's own paths), so a guard sent home stood at a closed door until the stuck rule moved it.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{BlockUpdateFlags, EntityRef, LevelRef, ServerHost};

use super::Seen;
use crate::rules::door::{self, Behind};

/// The doors each guard opened and has not closed yet, by entity id.
static OPENED: Mutex<Option<HashMap<u32, Vec<[i32; 3]>>>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut HashMap<u32, Vec<[i32; 3]>>) -> T) -> T {
    f(OPENED
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(HashMap::new))
}

/// The door block at `p` (its id and state text), when it is one a mob opens.
fn door_at(host: &dyn ServerHost, level: LevelRef, p: [i32; 3]) -> Option<(String, String)> {
    let state = level.block_state(host, p)?;
    let id = state.block().id(host).to_string();
    door::mob_door(&id).then_some(())?;
    Some((id, host.block_state_string(state)?))
}

/// Sets the door at `p` (its lower half) open or shut, as `DoorBlock.setOpen`: both halves, and the door's sound.
/// True when it changed.
fn set_open(host: &mut dyn ServerHost, level: LevelRef, p: [i32; 3], open: bool) -> bool {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let mut changed = false;
    let mut id = String::new();
    for half in [p, [p[0], p[1] + 1, p[2]]] {
        let Some((block, text)) = door_at(&*host, level, half) else {
            continue;
        };
        let Some(state) = door::with_open(&text, open).filter(|t| *t != text) else {
            continue;
        };
        if let Some(state) = host.block_state_id(&state) {
            changed |= level.set_block(host, half, state, flags).unwrap_or(false);
        }
        id = block;
    }
    if changed {
        let at = [f64::from(p[0]) + 0.5, f64::from(p[1]) + 0.5, f64::from(p[2]) + 0.5];
        let pitch = 0.9 + (p[0] ^ p[2]).rem_euclid(10) as f32 / 100.0;
        let _ = level.play_sound(
            host,
            &door::sound(&id, open),
            at,
            mod_api::SoundSource::Blocks,
            1.0,
            pitch,
        );
    }
    changed
}

/// Whether the door at `p` is shut: a lower half with `open=false`.
fn shut(host: &dyn ServerHost, level: LevelRef, p: [i32; 3]) -> bool {
    door_at(host, level, p).is_some_and(|(_, text)| text.contains("half=lower") && text.contains("open=false"))
}

/// One tick of guard `s` (asleep: `still`): a shut door just ahead of its walk opens; a door it opened and passed
/// shuts.
fn guard(host: &mut dyn ServerHost, level: LevelRef, e: EntityRef, pos: [f64; 3], still: bool) {
    let ahead = match host.mob(e).and_then(|m| m.wanted_position(&*host)) {
        Some(wanted) if !still => door::ahead(pos, wanted),
        _ => Vec::new(),
    };
    let mut opened = with(|m| m.remove(&e.id())).unwrap_or_default();
    opened.retain(|d| match door::behind(*d, pos, &ahead) {
        Behind::Keep => true,
        Behind::Forget => false,
        Behind::Close => {
            set_open(host, level, *d, false);
            false
        }
    });
    for c in ahead {
        if !opened.contains(&c) && shut(&*host, level, c) && set_open(host, level, c, true) {
            opened.push(c);
        }
    }
    if !opened.is_empty() {
        with(|m| m.insert(e.id(), opened));
    }
}

/// One tick of the level's guards.
pub fn run(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen]) {
    with(|m| m.retain(|id, _| seen.iter().any(|s| s.villager.id == *id && s.alive)));
    for s in seen.iter().filter(|s| s.guard && s.alive && !s.baby) {
        let still = host
            .living(s.entity)
            .is_some_and(|l| l.is_sleeping(&*host).unwrap_or(false));
        guard(host, level, s.entity, s.villager.pos, still);
    }
}
