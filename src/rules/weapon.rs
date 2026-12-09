//! A guard's weapon (the owner, 2026-12-08): an iron sword or an iron axe, by the config's shares. The choice is made
//! once per guard and kept in a tag (`TAG`); a guard of an older version keeps the weapon it holds.

/// The tag a guard keeps its weapon in: `gv:w:sword` or `gv:w:axe`.
pub const TAG: &str = "gv:w:";

/// A guard's weapon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weapon {
    Sword,
    Axe,
}

impl Weapon {
    pub fn item(self) -> &'static str {
        match self {
            Self::Sword => "minecraft:iron_sword",
            Self::Axe => "minecraft:iron_axe",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Sword => "sword",
            Self::Axe => "axe",
        }
    }
}

/// The shares of the weapons, from the config; they need not add up to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weapons {
    pub sword: f64,
    pub axe: f64,
    /// Added to an axe's blow instead of `[combat] attack_bonus` (an iron axe does 9 to a sword's 5).
    pub axe_bonus: f64,
}

impl Default for Weapons {
    fn default() -> Self {
        Self {
            sword: 0.7,
            axe: 0.3,
            axe_bonus: 0.0,
        }
    }
}

/// The weapon of a guard with seed `seed`.
pub fn choose(seed: u128, w: &Weapons) -> Weapon {
    let total = w.sword + w.axe;
    if total <= 0.0 {
        return Weapon::Sword;
    }
    let h = (seed as u64 ^ (seed >> 64) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let r = (h >> 11) as f64 / (1u64 << 53) as f64 * total;
    if r < w.sword { Weapon::Sword } else { Weapon::Axe }
}

/// The weapon kept in a guard's tags.
pub fn from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<Weapon> {
    let name = tags.into_iter().find_map(|t| t.strip_prefix(TAG))?;
    [Weapon::Sword, Weapon::Axe].into_iter().find(|w| w.name() == name)
}

/// The tag that keeps `weapon`.
pub fn tag(weapon: Weapon) -> String {
    format!("{TAG}{}", weapon.name())
}

/// Whether a guard gets its weapon back: its main hand holds nothing or another item (`held` names it). Vanilla's
/// villager brain empties the hand when a player stands by (`ShowTradesToPlayer`, for any villager, nitwits too).
pub fn put_back(held: Option<&str>, weapon: Weapon) -> bool {
    held != Some(weapon.item())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_or_other_hand_gets_the_weapon_back() {
        assert!(put_back(None, Weapon::Sword));
        assert!(put_back(Some("minecraft:bread"), Weapon::Sword));
        assert!(put_back(Some(Weapon::Axe.item()), Weapon::Sword));
        assert!(!put_back(Some(Weapon::Sword.item()), Weapon::Sword));
        assert!(!put_back(Some(Weapon::Axe.item()), Weapon::Axe));
    }

    #[test]
    fn the_weapons_follow_their_shares_and_are_kept() {
        let w = Weapons::default();
        let axes = (0..4000u128)
            .filter(|i| choose(i.wrapping_mul(0x2545_F491_4F6C_DD1D_1234_5678_9ABC_DEF1) ^ i, &w) == Weapon::Axe)
            .count();
        assert!((axes as f64 / 4000.0 - 0.3).abs() < 0.03, "{axes}");
        assert_eq!(choose(9, &w), choose(9, &w));
        assert_eq!(from_tags(["gv:a:2", &tag(Weapon::Axe)]), Some(Weapon::Axe));
        assert_eq!(from_tags(["gv:w:club"]), None);
        let swords = Weapons {
            axe: 0.0,
            ..Weapons::default()
        };
        assert!((0..100).all(|i| choose(i, &swords) == Weapon::Sword));
    }

    #[test]
    fn each_weapon_is_iron() {
        assert_eq!(Weapon::Axe.item(), "minecraft:iron_axe");
        assert_eq!(Weapon::Sword.item(), "minecraft:iron_sword");
    }
}
