//! The client's cache of the guards in view, filled once a client tick (design D2). A frame has no host to read the
//! world cheaply, so the render hooks note the villagers they are asked for and read the cache; the next tick reads
//! the mark (`mark::LOOK`) of those villagers. A guard is drawn from the second frame it is in view.
//!
//! A swing starts when a guard's hit counter changes. The tick only notes it; the first frame after starts it on
//! the frame's clock, so a swing may start a tick late but always plays from its start.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use mod_api::{AttachmentHolder, AttachmentQueries, ClientHost, Compound, ItemStack};

use super::mark::{GuardLook, LOOK};
use super::pose;

/// A guard as the cache keeps it.
#[derive(Clone, Debug, Default)]
struct Entry {
    look: GuardLook,
    /// A swing the tick saw that no frame has started yet.
    swing_due: bool,
    /// When the last swing started, on the frames' clock.
    swing_start: Option<f64>,
    /// The held stacks of `look.worn`, read for drawing.
    main: Option<ItemStack>,
    off: Option<ItemStack>,
    /// Within [`NEAR`] blocks of the camera at the last tick.
    near: bool,
}

/// How near a guard must be for its clothing pass (the owner's rule, 2026-12-08: the look costs more than 1 ms with
/// 20 guards, so a guard farther away shows the villager skin, its type layer and its armour only).
pub const NEAR: f64 = 32.0;

/// What a frame draws of a guard.
#[derive(Clone, Debug)]
pub struct Drawn {
    pub look: GuardLook,
    /// The swing's progress, 0 to 1; 0 when it does not swing.
    pub attack: f32,
    pub main: Option<ItemStack>,
    pub off: Option<ItemStack>,
    /// Whether it is near enough for the clothing pass.
    pub near: bool,
}

#[derive(Default)]
struct Cache {
    /// The villagers the render hooks were asked for since the last tick.
    seen: HashSet<u32>,
    guards: HashMap<u32, Entry>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Cache) -> R) -> R {
    f(CACHE
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(Cache::default))
}

/// Whether villager `id` is a guard; notes it for the next tick.
pub fn is_guard(id: u32) -> bool {
    with(|c| {
        c.seen.insert(id);
        c.guards.contains_key(&id)
    })
}

/// Guard `id` for a frame at `now` (the frame's clock, in ticks); None for a villager that is no guard.
pub fn drawn(id: u32, now: f64) -> Option<Drawn> {
    with(|c| {
        let e = c.guards.get_mut(&id)?;
        if std::mem::take(&mut e.swing_due) {
            e.swing_start = Some(now);
        }
        let attack = pose::swing_progress(e.swing_start.map(|s| s as f32), now as f32);
        Some(Drawn {
            look: e.look.clone(),
            attack,
            main: e.main.clone(),
            off: e.off.clone(),
            near: e.near,
        })
    })
}

/// The entry of a guard whose mark reads `look` now, from the entry before (`old`). Its held stacks are kept; the
/// tick reads them again when they changed.
fn next(old: Option<Entry>, look: GuardLook) -> Entry {
    match old {
        Some(old) => Entry {
            swing_due: old.swing_due || old.look.swings != look.swings,
            swing_start: old.swing_start,
            main: old.main.filter(|_| old.look.worn.main == look.worn.main),
            off: old.off.filter(|_| old.look.worn.off == look.worn.off),
            near: old.near,
            look,
        },
        // the first sight of a guard starts no swing
        None => Entry {
            look,
            ..Entry::default()
        },
    }
}

/// Whether a guard at `at` is within [`NEAR`] blocks of the camera at `camera`.
fn near(camera: [f64; 3], at: [f64; 3]) -> bool {
    let d: f64 = (0..3).map(|i| (camera[i] - at[i]).powi(2)).sum();
    d <= NEAR * NEAR
}

/// Each client tick: the marks of the villagers drawn lately.
pub fn tick(host: &mut dyn ClientHost) {
    let seen = with(|c| std::mem::take(&mut c.seen));
    let camera = host.camera().map(|c| c.position);
    let view: &dyn mod_api::Host = &*host;
    let mut marks = Vec::new();
    if let Ok(rows) = view.query(&LOOK) {
        for row in rows.iter().flatten() {
            if let AttachmentHolder::Entity(e) = row.holder
                && seen.contains(&e.id())
            {
                let near = match (camera, e.position(view)) {
                    (Some(c), Some(p)) => near(c, p),
                    _ => true,
                };
                marks.push((e.id(), row.value.clone(), near));
            }
        }
    }
    with(|c| {
        let mut old = std::mem::take(&mut c.guards);
        c.guards = marks
            .into_iter()
            .map(|(id, look, near)| {
                let mut e = next(old.remove(&id), look);
                e.near = near;
                (id, e)
            })
            .collect();
    });
    // a held stack is read from its NBT once, when it changes (an unknown item reads as none)
    let read = |nbt: &Option<Compound>| nbt.as_ref().and_then(|n| ItemStack::from_nbt(view, n));
    let todo: Vec<(u32, GuardLook)> = with(|c| {
        c.guards
            .iter()
            .filter(|(_, e)| {
                e.main.is_none() != e.look.worn.main.is_none() || e.off.is_none() != e.look.worn.off.is_none()
            })
            .map(|(id, e)| (*id, e.look.clone()))
            .collect()
    });
    for (id, look) in todo {
        let (main, off) = (read(&look.worn.main), read(&look.worn.off));
        with(|c| {
            if let Some(e) = c.guards.get_mut(&id) {
                e.main = main;
                e.off = off;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(swings: u32) -> GuardLook {
        GuardLook {
            swings,
            ..GuardLook::default()
        }
    }

    #[test]
    fn the_first_sight_starts_no_swing() {
        assert!(!next(None, look(5)).swing_due);
    }

    #[test]
    fn a_new_hit_starts_a_swing_on_the_next_frame() {
        let e = next(Some(next(None, look(5))), look(6));
        assert!(e.swing_due);
        with(|c| c.guards.insert(77, e));
        let first = drawn(77, 100.0).unwrap();
        assert_eq!(first.attack, 0.0);
        let mid = drawn(77, 103.0).unwrap();
        assert_eq!(mid.attack, 0.5);
        assert_eq!(drawn(77, 107.0).unwrap().attack, 0.0);
        with(|c| c.guards.remove(&77));
    }

    #[test]
    fn the_clothing_pass_is_for_guards_within_32_blocks() {
        assert!(near([0.0, 64.0, 0.0], [20.0, 64.0, 20.0]));
        assert!(near([0.0, 64.0, 0.0], [32.0, 64.0, 0.0]));
        assert!(!near([0.0, 64.0, 0.0], [30.0, 64.0, 12.0]));
    }
}
