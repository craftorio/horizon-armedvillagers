//! A guard's armour: its set of pieces (`rules::armour::armour_set`) and the material of each piece
//! (`rules::armour::materials`: leather dyed in the colour of its coat, chainmail or iron). Both are chosen once
//! and kept in tags, so a lost piece comes back the same and a slot outside the set stays empty.

use mod_api::{EquipmentSlot, ItemKey, ItemStack, LivingRef, Registrar, ServerHost, Tag};

use super::Seen;
use crate::rules::armour::{self, ArmourChances, Material};
use crate::rules::weapon::{self, Weapon, Weapons};

/// The item keys of the armour pieces: by material, then slot (head to feet); and of the weapons.
pub struct Pieces {
    armour: [[ItemKey; 4]; 3],
    sword: ItemKey,
    axe: ItemKey,
}

impl Pieces {
    pub fn register(r: &mut dyn Registrar) -> Self {
        let m = [Material::Leather, Material::Chainmail, Material::Iron];
        Self {
            armour: m.map(|m| std::array::from_fn(|i| r.item_key(m.item(i)))),
            sword: r.item_key(Weapon::Sword.item()),
            axe: r.item_key(Weapon::Axe.item()),
        }
    }

    /// The weapon of `item`, when it is one of ours.
    pub fn weapon_of(&self, item: ItemKey) -> Option<Weapon> {
        [(self.sword, Weapon::Sword), (self.axe, Weapon::Axe)]
            .into_iter()
            .find_map(|(k, w)| (k == item).then_some(w))
    }
}

/// Puts the guard's weapon in its hand when the hand is empty: the one kept in its tags, else the one it holds (an
/// older guard keeps its sword), else a new choice by the shares.
pub fn arm_hand(host: &mut dyn ServerHost, living: LivingRef, s: &Seen, pieces: &Pieces, shares: &Weapons) {
    let tags = s.entity.tags(&*host).unwrap_or_default();
    let held = living.equipment(host, EquipmentSlot::MainHand);
    let kept = weapon::from_tags(tags.iter().map(String::as_str));
    let choice = match kept {
        Some(w) => w,
        None => {
            let w = held
                .as_ref()
                .and_then(|h| pieces.weapon_of(h.item()))
                .unwrap_or_else(|| weapon::choose(seed(s), shares));
            let _ = s.entity.add_tag(host, &weapon::tag(w));
            w
        }
    };
    if held.is_none() {
        let key = if choice == Weapon::Axe {
            pieces.axe
        } else {
            pieces.sword
        };
        let _ = living.set_equipment(host, EquipmentSlot::MainHand, ItemStack::new(key, 1));
    }
}

/// Puts a guard's weapon back in its main hand when something took it: vanilla's villager brain empties the hand
/// while a player stands by (`ShowTradesToPlayer`) and when it stops.
pub fn keep_weapon(host: &mut dyn ServerHost, living: LivingRef, s: &Seen, pieces: &Pieces) {
    let tags = s.entity.tags(&*host).unwrap_or_default();
    let Some(weapon) = weapon::from_tags(tags.iter().map(String::as_str)) else {
        return;
    };
    let held = living.equipment(host, EquipmentSlot::MainHand);
    let id = held.as_ref().map(|h| h.item().id(&*host).to_string());
    if weapon::put_back(id.as_deref(), weapon) {
        let key = if weapon == Weapon::Axe {
            pieces.axe
        } else {
            pieces.sword
        };
        let _ = living.set_equipment(host, EquipmentSlot::MainHand, ItemStack::new(key, 1));
    }
}

const SLOTS: [EquipmentSlot; 4] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];

/// The seed of a guard's first choices: a mod cannot read an entity's UUID, so its id and where it stands; the
/// tags keep what it gave.
fn seed(s: &Seen) -> u128 {
    let [x, y, z] = s.villager.pos.map(|v| v.to_bits());
    u128::from(s.villager.id) << 96 ^ u128::from(x ^ y.rotate_left(21) ^ z.rotate_left(42))
}

/// Puts on the guard's armour: the pieces of its set, each of its material. A guard that had no materials yet (an
/// older version gave iron only) changes the pieces it wears to its new materials once.
pub fn wear(host: &mut dyn ServerHost, living: LivingRef, s: &Seen, pieces: &Pieces, chances: &ArmourChances) {
    let tags = s.entity.tags(&*host).unwrap_or_default();
    let set = match armour::from_tags(tags.iter().map(String::as_str)) {
        Some(set) => set,
        None => {
            let set = armour::armour_set(seed(s), chances);
            let _ = s.entity.add_tag(host, &armour::tag(set));
            set
        }
    };
    if set == 0 {
        return;
    }
    let (materials, fresh) = match armour::materials_from_tags(tags.iter().map(String::as_str)) {
        Some(m) => (m, false),
        None => {
            let m = armour::materials(seed(s), &chances.materials);
            let _ = s.entity.add_tag(host, &armour::materials_tag(&m));
            (m, true)
        }
    };
    let coat = host
        .merchant(s.entity)
        .and_then(|m| m.villager_type(&*host))
        .map(|t| armour::coat_colour(&crate::look::mark::variant_of(&t)))
        .unwrap_or_else(|| armour::coat_colour("plains"));
    for (i, slot) in SLOTS.into_iter().enumerate() {
        if !armour::wears(set, i) {
            continue;
        }
        let key = pieces.armour[materials[i] as usize][i];
        let worn = living.equipment(host, slot);
        if worn.as_ref().is_some_and(|w| !fresh || w.item() == key) {
            continue;
        }
        let Some(mut stack) = ItemStack::new(key, 1) else {
            continue;
        };
        if materials[i] == Material::Leather {
            let mut patch = mod_api::Compound::new();
            patch.insert("minecraft:dyed_color".into(), Tag::Int(coat));
            let _ = stack.apply_components(&patch);
        }
        let _ = living.set_equipment(host, slot, Some(stack));
    }
}
