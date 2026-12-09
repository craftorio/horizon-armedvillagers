//! The bread crumbs of an eating guard, made on each client as vanilla makes a remote eater's crumbs: the client
//! knows the meal from the guard's mark (`mark::Eat`) and adds the item particles of the bread in its hand
//! (`item_particle_options`, the game's own eating sprites) at its mouth, 5 on each beat of the meal and 16 when it
//! is eaten (`rules::eat`). No packet goes over the network for them, and they are the sprites the game uses for its
//! own eating. The eating sound is the server's (`server::eat`).

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{ClientHost, EntityRef, ItemStack};

use super::mark::Eat;
use crate::rules::eat;

const BREAD: &str = "minecraft:bread";

/// The guards whose meal a client tick saw: the meal and how many ticks it has gone on.
static MEALS: Mutex<Option<HashMap<u32, (Eat, i64)>>> = Mutex::new(None);

/// How many crumbs are due on a client tick for a guard whose meal was `was` (and had gone on `ticks`) and is `now`:
/// the beats while it eats, and the last crumbs when it is eaten. The meal's ticks after this tick come back too.
pub fn due(was: Option<(Eat, i64)>, now: Eat) -> (usize, i64) {
    match (was, now) {
        (Some((Eat::Eating, t)), Eat::Eating) => {
            let t = t + 1;
            (if eat::beat(t) { eat::BEAT_CRUMBS } else { 0 }, t)
        }
        (_, Eat::Eating) => (0, 0),
        (Some((Eat::Eating, _)), Eat::None) => (eat::END_CRUMBS, 0),
        _ => (0, 0),
    }
}

/// Each client tick: the crumbs of the guards `guards` (entity, meal, the stack in its main hand).
pub fn tick(host: &mut dyn ClientHost, guards: &[(EntityRef, Eat, Option<ItemStack>)], tick: i64) {
    let mut todo = Vec::new();
    {
        let mut meals = MEALS.lock().unwrap_or_else(|p| p.into_inner());
        let meals = meals.get_or_insert_with(HashMap::new);
        meals.retain(|id, _| guards.iter().any(|g| g.0.id() == *id));
        for (e, now, stack) in guards {
            let (count, t) = due(meals.get(&e.id()).copied(), *now);
            meals.insert(e.id(), (*now, t));
            if count > 0 {
                todo.push((*e, count, stack.clone()));
            }
        }
    }
    for (e, count, stack) in todo {
        // the meal's end: the hand holds the weapon again, so the crumbs are of bread
        let bread = bread(&*host);
        let stack = stack.filter(|s| bread.as_ref().is_some_and(|b| b.item() == s.item()));
        let options = match stack.or(bread) {
            Some(s) => host.item_particle_options(&s),
            None => None,
        };
        let (Some(options), Some(eye), Some(rot)) = (options, e.eye_position(&*host), e.rotation(&*host)) else {
            continue;
        };
        let mut rng = eat::Rng::new(u64::from(e.id()) << 32 ^ tick as u64);
        for c in eat::crumbs(&mut rng, eye, rot[0], rot[1], count) {
            let _ = host.add_particle(&options, c.at, c.motion);
        }
    }
}

/// A bread, for the crumbs of a meal whose hand already holds the weapon again.
fn bread(host: &dyn ClientHost) -> Option<ItemStack> {
    let key = host.item_key(&mod_api::Identifier::parse(BREAD).ok()?)?;
    ItemStack::new(key, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crumbs_come_on_the_beats_and_at_the_end() {
        let mut was = None;
        let mut beats = Vec::new();
        let (n, t) = due(was, Eat::Eating);
        assert_eq!((n, t), (0, 0));
        was = Some((Eat::Eating, t));
        for _ in 0..31 {
            let (n, t) = due(was, Eat::Eating);
            if n > 0 {
                assert_eq!(n, eat::BEAT_CRUMBS);
                beats.push(t);
            }
            was = Some((Eat::Eating, t));
        }
        assert_eq!(beats, [8, 12, 16, 20, 24, 28]);
        assert_eq!(due(was, Eat::None).0, eat::END_CRUMBS);
    }

    #[test]
    fn a_stopped_meal_and_no_meal_make_no_crumbs() {
        assert_eq!(due(Some((Eat::Eating, 10)), Eat::Stopped).0, 0);
        assert_eq!(due(None, Eat::None).0, 0);
        assert_eq!(due(Some((Eat::Stopped, 0)), Eat::None).0, 0);
    }
}
