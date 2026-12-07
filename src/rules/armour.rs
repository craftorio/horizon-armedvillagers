//! Which armour pieces a guard wears (the owner's rule, 2026-12-08): as vanilla's zombies, not every guard wears
//! the full iron set. A share of guards wear armour at all; an armoured guard gets each piece by its own chance, and
//! at least one. The set is chosen once per guard, from a seed, and kept in a tag (`TAG` + the set), so putting
//! armour back gives exactly that set and never fills the other slots. Pure, so it is tested.

/// The tag a guard keeps its set in: `gv:a:<set>`, the set a mask of head 1, chest 2, legs 4, feet 8.
pub const TAG: &str = "gv:a:";

/// The chances, from the config.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmourChances {
    /// The share of guards that wear any armour, 0 to 1; the others wear only their clothing.
    pub armoured: f64,
    /// For an armoured guard, the chance of each piece: head, chest, legs, feet.
    pub slots: [f64; 4],
}

/// The defaults: 40% of guards wear armour (the owner); for those, vanilla's chances of a zombie's pieces on
/// Normal difficulty (`Mob.populateDefaultEquipmentSlots`: boots first, then each next piece with 75%): feet 100%,
/// legs 75%, chest 56%, head 42%.
impl Default for ArmourChances {
    fn default() -> Self {
        Self {
            armoured: 0.4,
            slots: [0.42, 0.56, 0.75, 1.0],
        }
    }
}

/// A number from 0 to 1 for `seed` and `salt` (splitmix64).
fn unit(seed: u128, salt: u64) -> f64 {
    let mut z = (seed as u64 ^ (seed >> 64) as u64).wrapping_add(salt.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// The set of a guard with seed `uuid`: 0 for no armour; else the pieces by their chances, and the chestplate
/// when none came up.
pub fn armour_set(uuid: u128, c: &ArmourChances) -> u8 {
    if unit(uuid, 0) >= c.armoured {
        return 0;
    }
    let set = (0..4).fold(0u8, |set, i| {
        if unit(uuid, i + 1) < c.slots[i as usize] {
            set | 1 << i
        } else {
            set
        }
    });
    if set == 0 { 2 } else { set }
}

/// Whether set `set` has slot `i` (0 head to 3 feet).
pub fn wears(set: u8, i: usize) -> bool {
    set & (1 << i) != 0
}

/// The set kept in a guard's tags, if it has one.
pub fn from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<u8> {
    tags.into_iter()
        .find_map(|t| t.strip_prefix(TAG))
        .and_then(|v| v.parse::<u8>().ok())
        .filter(|set| *set < 16)
}

/// The tag that keeps set `set`.
pub fn tag(set: u8) -> String {
    format!("{TAG}{set}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sets(n: u128, c: &ArmourChances) -> Vec<u8> {
        (0..n)
            .map(|i| armour_set(i.wrapping_mul(0x1234_5678_9ABC_DEF1_0FED_CBA9_8765_4321) ^ i, c))
            .collect()
    }

    #[test]
    fn about_the_share_of_guards_wear_armour_and_each_at_least_one_piece() {
        let c = ArmourChances::default();
        let all = sets(4000, &c);
        let armoured = all.iter().filter(|s| **s != 0).count() as f64 / all.len() as f64;
        assert!((0.36..0.44).contains(&armoured), "{armoured}");
        let chest = all.iter().filter(|s| wears(**s, 1)).count() as f64 / all.len() as f64;
        assert!((0.18..0.27).contains(&chest), "{chest}");
        let feet = all.iter().filter(|s| wears(**s, 3)).count() as f64 / all.len() as f64;
        assert!(
            (feet - armoured).abs() < 1e-9,
            "every armoured guard has boots by default"
        );
        assert!(all.iter().all(|s| *s < 16));
    }

    #[test]
    fn a_guard_keeps_its_set() {
        let c = ArmourChances::default();
        assert_eq!(armour_set(42, &c), armour_set(42, &c));
        assert_eq!(from_tags(["gv:p:1", &tag(5)]), Some(5));
        assert_eq!(from_tags(["gv:a:x", "other"]), None);
        assert_eq!(from_tags(["gv:a:99"]), None);
    }

    #[test]
    fn no_share_means_no_armour_and_full_chances_the_full_set() {
        let none = ArmourChances {
            armoured: 0.0,
            ..ArmourChances::default()
        };
        assert!(sets(200, &none).iter().all(|s| *s == 0));
        let full = ArmourChances {
            armoured: 1.0,
            slots: [1.0; 4],
        };
        assert!(sets(200, &full).iter().all(|s| *s == 15));
        let only_chance_zero = ArmourChances {
            armoured: 1.0,
            slots: [0.0; 4],
        };
        assert!(sets(200, &only_chance_zero).iter().all(|s| *s == 2));
    }
}
