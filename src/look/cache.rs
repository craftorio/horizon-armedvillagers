//! The client's cache of the guards in view, filled once a client tick (design D2). A frame has no host to read the
//! world cheaply, so the render hooks note the villagers they are asked for and read the cache; the next tick reads
//! the mark (`mark::LOOK`) of those villagers. A guard is drawn from the second frame it is in view.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use mod_api::{AttachmentHolder, AttachmentQueries, ClientHost};

use super::mark::{GuardLook, LOOK};

#[derive(Default)]
struct Cache {
    /// The villagers the render hooks were asked for since the last tick.
    seen: HashSet<u32>,
    guards: HashMap<u32, GuardLook>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Cache) -> R) -> R {
    f(CACHE
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(Cache::default))
}

/// Guard `id` as the last tick read it, None for a villager that is no guard; notes it for the next tick.
pub fn guard(id: u32) -> Option<GuardLook> {
    with(|c| {
        c.seen.insert(id);
        c.guards.get(&id).cloned()
    })
}

/// Whether villager `id` is a guard.
pub fn is_guard(id: u32) -> bool {
    with(|c| c.guards.contains_key(&id))
}

/// Each client tick: the marks of the villagers drawn lately.
pub fn tick(host: &mut dyn ClientHost) {
    let seen = with(|c| std::mem::take(&mut c.seen));
    let view: &dyn mod_api::Host = &*host;
    let mut guards = HashMap::new();
    if let Ok(rows) = view.query(&LOOK) {
        for row in rows.iter().flatten() {
            if let AttachmentHolder::Entity(e) = row.holder
                && seen.contains(&e.id())
            {
                guards.insert(e.id(), row.value.clone());
            }
        }
    }
    with(|c| c.guards = guards);
}
