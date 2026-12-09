//! The guard spawn egg (the owner, 2026-12-09): an item on vanilla's villager spawn egg
//! (`data/armed_villagers/horizon/item/guard_spawn_egg.json`). Used on a block, a villager steps out with the guard
//! tag (`server::egg`); the villager's type comes from the biome, and the tag makes it a guard with the usual kit. A guard with no village near keeps the spot it first stood on as
//! its home (`homeless_key`).

/// The egg's item id.
pub const ITEM: &str = "armed_villagers:guard_spawn_egg";
/// The creative tab it is listed in.
pub const TAB: &str = "minecraft:spawn_eggs";

/// The block a guard steps out at: the one on the clicked face of the clicked block.
pub fn spawn_block(pos: [i32; 3], face: [i32; 3]) -> [i32; 3] {
    [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]]
}

/// The home key of a guard with no village: the block it stands on.
pub fn homeless_key(pos: [f64; 3]) -> [i32; 3] {
    pos.map(|v| v.floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = include_str!("../../data/armed_villagers/horizon/item/guard_spawn_egg.json");

    #[test]
    fn the_egg_is_a_villager_egg_that_spawns_a_guard() {
        let flat: String = DATA.split_whitespace().collect();
        assert!(flat.contains(r#""template":"minecraft:villager_spawn_egg""#));
        assert!(
            flat.contains(r#""minecraft:entity_data":{"id":"minecraft:villager","Tags":["armed_villagers:guard"]}"#)
        );
        assert_eq!(crate::rules::GUARD_TAG, "armed_villagers:guard");
        // the engine takes an item as a spawn egg by its id
        assert!(ITEM.ends_with("_spawn_egg"));
    }

    #[test]
    fn the_guard_steps_out_on_the_clicked_face() {
        assert_eq!(spawn_block([5, 63, 7], [0, 1, 0]), [5, 64, 7]);
        assert_eq!(spawn_block([5, 63, 7], [-1, 0, 0]), [4, 63, 7]);
    }

    #[test]
    fn a_homeless_guard_keeps_the_block_it_stands_on() {
        assert_eq!(homeless_key([10.7, 64.0, -3.2]), [10, 64, -4]);
    }
}
