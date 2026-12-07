//! What a guard wears and holds, as its clients draw it (design D5 and D7). A client cannot read another entity's
//! equipment (`living_equipment` answers None there), so the server reads it and puts it into the mark: for each
//! armour piece its equipment asset, dye and glint, and the two held stacks as saved NBT.

use mod_api::{ComponentId, Compound, EntityRef, EquipmentSlot, ItemResource, ItemStack, ServerHost, Tag};

/// The armour slots, in the order `Worn::armour` keeps them.
pub const ARMOUR_SLOTS: [EquipmentSlot; 4] = [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
];
const NAMES: [&str; 4] = ["Head", "Chest", "Legs", "Feet"];

/// One armour piece as it is drawn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Armour {
    /// The `minecraft:equippable` asset (`minecraft:iron`).
    pub asset: String,
    /// The `minecraft:dyed_color`, 0xRRGGBB.
    pub dye: Option<i32>,
    /// `ItemStack.hasFoil`: drawn with the glint.
    pub foil: bool,
}

/// Everything the guard wears and holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Worn {
    /// Head, chest, legs and feet.
    pub armour: [Option<Armour>; 4],
    /// The held stacks, as saved (`{id, count, components}`).
    pub main: Option<Compound>,
    pub off: Option<Compound>,
}

/// The equipment asset a piece is drawn with, from its `minecraft:equippable` component.
fn asset_of(tag: &Tag) -> Option<String> {
    let Tag::Compound(c) = tag else { return None };
    match c.get(&"asset_id".into())? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// The dye of a `minecraft:dyed_color` component: an int, or `{rgb}` as older saves have it.
pub fn dye_of(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Int(rgb) => Some(*rgb),
        Tag::Compound(c) => match c.get(&"rgb".into())? {
            Tag::Int(rgb) => Some(*rgb),
            _ => None,
        },
        _ => None,
    }
}

fn armour_of(host: &dyn mod_api::Host, stack: &ItemStack) -> Option<Armour> {
    let item = ItemResource::of(stack);
    let asset = item
        .value(host, &ComponentId::new("minecraft:equippable")?)
        .as_ref()
        .and_then(asset_of)?;
    let dye = item
        .value(host, &ComponentId::new("minecraft:dyed_color")?)
        .as_ref()
        .and_then(dye_of);
    Some(Armour {
        asset,
        dye,
        foil: item.foil(host),
    })
}

/// What guard `e` wears and holds now.
pub fn read(host: &dyn ServerHost, e: EntityRef) -> Worn {
    let view: &dyn mod_api::Host = host;
    let Some(living) = view.living(e) else {
        return Worn::default();
    };
    let stack = |slot| living.equipment(view, slot);
    let armour = ARMOUR_SLOTS.map(|slot| stack(slot).and_then(|s| armour_of(view, &s)));
    Worn {
        armour,
        main: stack(EquipmentSlot::MainHand).and_then(|s| s.to_nbt(view)),
        off: stack(EquipmentSlot::OffHand).and_then(|s| s.to_nbt(view)),
    }
}

/// The item id of a saved stack (`minecraft:crossbow`).
pub fn item_id(stack: &Compound) -> Option<String> {
    match stack.get(&"id".into())? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

pub fn encode(w: &Worn, c: &mut Compound) {
    for (name, piece) in NAMES.iter().zip(&w.armour) {
        if let Some(a) = piece {
            let mut p = Compound::new();
            p.insert("Asset".into(), Tag::String(a.asset.as_str().into()));
            if let Some(dye) = a.dye {
                p.insert("Dye".into(), Tag::Int(dye));
            }
            p.insert("Foil".into(), Tag::Byte(i8::from(a.foil)));
            c.insert((*name).into(), Tag::Compound(p));
        }
    }
    for (name, stack) in [("Main", &w.main), ("Off", &w.off)] {
        if let Some(s) = stack {
            c.insert(name.into(), Tag::Compound(s.clone()));
        }
    }
}

pub fn decode(c: &Compound) -> Worn {
    let piece = |name: &str| {
        let Some(Tag::Compound(p)) = c.get(&name.into()) else {
            return None;
        };
        let Some(Tag::String(asset)) = p.get(&"Asset".into()) else {
            return None;
        };
        Some(Armour {
            asset: asset.to_string_lossy(),
            dye: p.get(&"Dye".into()).and_then(dye_of),
            foil: matches!(p.get(&"Foil".into()), Some(Tag::Byte(b)) if *b != 0),
        })
    };
    let stack = |name: &str| match c.get(&name.into()) {
        Some(Tag::Compound(s)) => Some(s.clone()),
        _ => None,
    };
    Worn {
        armour: NAMES.map(piece),
        main: stack("Main"),
        off: stack("Off"),
    }
}

/// A layer of an armour piece: its texture and its tint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmourLayer {
    pub sprite: String,
    pub tint: u32,
}

/// Undyed leather (`equipment/leather.json`, `color_when_undyed`).
const LEATHER: u32 = 0xA0_6540;

/// The layers a piece is drawn with, as `equipment/<asset>.json` of vanilla gives them: `entity/equipment/humanoid/
/// <name>` (`<ns>:entity/...` for a mod's asset), `humanoid_leggings` for the leggings (`legs`). Leather is dyed
/// and has an undyed overlay.
pub fn layers(a: &Armour, legs: bool) -> Vec<ArmourLayer> {
    let (ns, name) = a.asset.split_once(':').unwrap_or(("minecraft", a.asset.as_str()));
    let kind = if legs { "humanoid_leggings" } else { "humanoid" };
    // the game's atlas names vanilla's sprites without their namespace
    let sprite = |n: &str| match ns {
        "minecraft" => format!("entity/equipment/{kind}/{n}"),
        _ => format!("{ns}:entity/equipment/{kind}/{n}"),
    };
    let dye = a.dye.map(|d| (d as u32) & 0xFF_FFFF);
    if ns == "minecraft" && name == "leather" {
        return vec![
            ArmourLayer {
                sprite: sprite("leather"),
                tint: dye.unwrap_or(LEATHER),
            },
            ArmourLayer {
                sprite: sprite("leather_overlay"),
                tint: 0xFF_FFFF,
            },
        ];
    }
    vec![ArmourLayer {
        sprite: sprite(name),
        tint: dye.unwrap_or(0xFF_FFFF),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(asset: &str, dye: Option<i32>, foil: bool) -> Armour {
        Armour {
            asset: asset.to_owned(),
            dye,
            foil,
        }
    }

    #[test]
    fn iron_is_one_layer_and_its_leggings_have_their_own_texture() {
        let iron = piece("minecraft:iron", None, false);
        let l = layers(&iron, false);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].sprite, "entity/equipment/humanoid/iron");
        assert_eq!(layers(&iron, true)[0].sprite, "entity/equipment/humanoid_leggings/iron");
    }

    #[test]
    fn leather_is_dyed_under_an_undyed_overlay() {
        let red = layers(&piece("minecraft:leather", Some(0xB0_2E26), false), false);
        assert_eq!((red[0].tint, red[1].tint), (0xB0_2E26, 0xFF_FFFF));
        assert_eq!(red[1].sprite, "entity/equipment/humanoid/leather_overlay");
        assert_eq!(layers(&piece("minecraft:leather", None, false), false)[0].tint, LEATHER);
    }

    #[test]
    fn a_mods_asset_keeps_its_namespace() {
        let l = layers(&piece("mymod:bronze", None, false), false);
        assert_eq!(l[0].sprite, "mymod:entity/equipment/humanoid/bronze");
    }

    #[test]
    fn the_codec_keeps_what_is_worn() {
        let mut sword = Compound::new();
        sword.insert("id".into(), Tag::String("minecraft:iron_sword".into()));
        let w = Worn {
            armour: [
                Some(piece("minecraft:iron", None, true)),
                None,
                Some(piece("minecraft:leather", Some(5), false)),
                None,
            ],
            main: Some(sword),
            off: None,
        };
        let mut c = Compound::new();
        encode(&w, &mut c);
        assert_eq!(decode(&c), w);
        assert_eq!(
            item_id(w.main.as_ref().unwrap()).as_deref(),
            Some("minecraft:iron_sword")
        );
    }

    #[test]
    fn a_dye_reads_from_an_int_or_an_old_compound() {
        assert_eq!(dye_of(&Tag::Int(7)), Some(7));
        let mut old = Compound::new();
        old.insert("rgb".into(), Tag::Int(9));
        assert_eq!(dye_of(&Tag::Compound(old)), Some(9));
    }
}
