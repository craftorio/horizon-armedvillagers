//! Which armour pieces a guard wears (the owner's rule, 2026-12-08): as vanilla's zombies, not every guard wears
//! the full iron set. A share of guards wear armour at all; an armoured guard gets each piece by its own chance, and
//! at least one. The set is chosen once per guard, from a seed, and kept in a tag (`TAG` + the set), so putting
//! armour back gives exactly that set and never fills the other slots. Pure, so it is tested.

/// The tag a guard keeps its set in: `gv:a:<set>`, the set a mask of head 1, chest 2, legs 4, feet 8.
pub const TAG: &str = "gv:a:";
/// The tag a guard keeps the material of each piece in: `gv:m:<four letters>`, head to feet, `l` leather, `c`
/// chainmail, `i` iron (the owner, 2026-12-08). A guard of an older version has none, and gets one chosen once.
pub const MATERIAL_TAG: &str = "gv:m:";

/// What an armour piece is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    /// Leather, dyed in the colour of the guard's coat.
    Leather,
    Chainmail,
    Iron,
}

impl Material {
    fn letter(self) -> char {
        match self {
            Self::Leather => 'l',
            Self::Chainmail => 'c',
            Self::Iron => 'i',
        }
    }

    fn of(letter: char) -> Option<Self> {
        match letter {
            'l' => Some(Self::Leather),
            'c' => Some(Self::Chainmail),
            'i' => Some(Self::Iron),
            _ => None,
        }
    }

    /// The item id of this material's piece for slot `i` (0 head to 3 feet).
    pub fn item(self, i: usize) -> &'static str {
        const PIECES: [[&str; 4]; 3] = [
            [
                "minecraft:leather_helmet",
                "minecraft:leather_chestplate",
                "minecraft:leather_leggings",
                "minecraft:leather_boots",
            ],
            [
                "minecraft:chainmail_helmet",
                "minecraft:chainmail_chestplate",
                "minecraft:chainmail_leggings",
                "minecraft:chainmail_boots",
            ],
            [
                "minecraft:iron_helmet",
                "minecraft:iron_chestplate",
                "minecraft:iron_leggings",
                "minecraft:iron_boots",
            ],
        ];
        PIECES[self as usize][i]
    }
}

/// The shares of the materials of a piece, from the config; they need not add up to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Materials {
    pub leather: f64,
    pub chainmail: f64,
    pub iron: f64,
}

impl Default for Materials {
    fn default() -> Self {
        Self {
            leather: 0.6,
            chainmail: 0.25,
            iron: 0.15,
        }
    }
}

/// The material of each of the four pieces of a guard with seed `seed`, each by the shares on its own.
pub fn materials(seed: u128, m: &Materials) -> [Material; 4] {
    let total = m.leather + m.chainmail + m.iron;
    std::array::from_fn(|i| {
        if total <= 0.0 {
            return Material::Iron;
        }
        let r = unit(seed, 10 + i as u64) * total;
        if r < m.leather {
            Material::Leather
        } else if r < m.leather + m.chainmail {
            Material::Chainmail
        } else {
            Material::Iron
        }
    })
}

/// The materials kept in a guard's tags, if it has them.
pub fn materials_from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<[Material; 4]> {
    let text = tags.into_iter().find_map(|t| t.strip_prefix(MATERIAL_TAG))?;
    let list: Vec<Material> = text.chars().map(Material::of).collect::<Option<_>>()?;
    list.try_into().ok()
}

/// The tag that keeps `materials`.
pub fn materials_tag(materials: &[Material; 4]) -> String {
    let letters: String = materials.iter().map(|m| m.letter()).collect();
    format!("{MATERIAL_TAG}{letters}")
}

/// The colour of a guard's coat for its villager type (`plains`, `taiga`...), 0xRRGGBB: the main robe colour of
/// vanilla's type texture, as the coat art takes it (`tools/clothing-from-reference.py`, `TYPE_COATS`). Leather is
/// dyed in it. A type of another mod gets the plains colour.
pub fn coat_colour(villager_type: &str) -> i32 {
    match villager_type {
        "desert" => 0xD1A365,
        "jungle" => 0xDBAC3A,
        "savanna" => 0x801F2A,
        "snow" => 0xCAC0A1,
        "swamp" => 0x465828,
        "taiga" => 0x553A30,
        _ => 0x6E504A,
    }
}

/// The chances, from the config.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmourChances {
    /// The share of guards that wear any armour, 0 to 1; the others wear only their clothing.
    pub armoured: f64,
    /// For an armoured guard, the chance of each piece: head, chest, legs, feet.
    pub slots: [f64; 4],
    /// What each piece is made of.
    pub materials: Materials,
}

/// The defaults: 40% of guards wear armour (the owner); for those, vanilla's chances of a zombie's pieces on
/// Normal difficulty (`Mob.populateDefaultEquipmentSlots`: boots first, then each next piece with 75%): feet 100%,
/// legs 75%, chest 56%, head 42%.
impl Default for ArmourChances {
    fn default() -> Self {
        Self {
            armoured: 0.4,
            slots: [0.42, 0.56, 0.75, 1.0],
            materials: Materials::default(),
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
    fn the_materials_follow_their_shares_and_are_kept() {
        let m = Materials::default();
        let mut count = [0usize; 3];
        for i in 0..4000u128 {
            for piece in materials(i.wrapping_mul(0x9E37_79B9_7F4A_7C15_F39C_C060_5CED_C835), &m) {
                count[piece as usize] += 1;
            }
        }
        let share = |n: usize| n as f64 / 16_000.0;
        assert!((share(count[0]) - 0.6).abs() < 0.03, "{count:?}");
        assert!((share(count[1]) - 0.25).abs() < 0.03, "{count:?}");
        assert!((share(count[2]) - 0.15).abs() < 0.03, "{count:?}");
        assert_eq!(materials(77, &m), materials(77, &m));
        let all = materials(77, &m);
        assert_eq!(materials_from_tags(["gv:a:3", &materials_tag(&all)]), Some(all));
        assert_eq!(materials_from_tags(["gv:m:lcx"]), None);
        assert_eq!(materials_from_tags(["gv:a:3"]), None);
        // iron only, as before
        let iron = Materials {
            leather: 0.0,
            chainmail: 0.0,
            iron: 1.0,
        };
        assert_eq!(materials(5, &iron), [Material::Iron; 4]);
    }

    #[test]
    fn each_material_has_its_pieces_and_leather_takes_the_coat_colour() {
        assert_eq!(Material::Leather.item(0), "minecraft:leather_helmet");
        assert_eq!(Material::Chainmail.item(2), "minecraft:chainmail_leggings");
        assert_eq!(Material::Iron.item(3), "minecraft:iron_boots");
        assert_eq!(coat_colour("savanna"), 0x801F2A);
        assert_eq!(coat_colour("mymod:moon"), coat_colour("plains"));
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
            ..ArmourChances::default()
        };
        assert!(sets(200, &full).iter().all(|s| *s == 15));
        let only_chance_zero = ArmourChances {
            armoured: 1.0,
            slots: [0.0; 4],
            ..ArmourChances::default()
        };
        assert!(sets(200, &only_chance_zero).iter().all(|s| *s == 2));
    }
}
