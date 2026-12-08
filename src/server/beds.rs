//! Guards keep no bed (`rules::sleep::release_bed`). A villager claims a bed in its brain's `minecraft:home`
//! memory, and the engine counts a bed as taken while a living villager remembers it: a villager may breed only
//! when a bed nobody claims is near for the baby. So by day a guard that holds a claim forgets it. The mod API
//! has no call for a brain memory, so the guard runs `data remove` on itself; that reloads the guard from its
//! data, so it runs only for a guard that holds a bed and does not fight.

use mod_api::{LevelRef, PermissionLevel, ServerHost, Tag};

use super::Seen;
use crate::rules::sleep;

const HOME: &str = "minecraft:home";
const FORGET: &str = "data remove entity @s Brain.memories.\"minecraft:home\"";

pub fn run(host: &mut dyn ServerHost, level: LevelRef, seen: &[Seen], night: bool) {
    let Some(now) = level.game_time(host) else { return };
    for s in seen.iter().filter(|s| s.guard && s.alive) {
        let fighting = host.mob(s.entity).and_then(|m| m.target(host)).is_some();
        if !sleep::release_bed(night, now, fighting) || !holds_bed(host, s) {
            continue;
        }
        let _ = s.entity.run_command(host, FORGET, PermissionLevel::Gamemasters);
    }
}

/// Whether the guard remembers a bed as its own.
fn holds_bed(host: &mut dyn ServerHost, s: &Seen) -> bool {
    let Some(nbt) = s.entity.nbt(host) else { return false };
    let memories = match nbt.get(&"Brain".into()) {
        Some(Tag::Compound(brain)) => brain.get(&"memories".into()).cloned(),
        _ => None,
    };
    matches!(memories, Some(Tag::Compound(m)) if m.contains_key(&HOME.into()))
}
