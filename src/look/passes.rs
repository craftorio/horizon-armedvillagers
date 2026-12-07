//! The guard's texture passes (change `look-villager-skin`, design D6): the vanilla villager skin, the vanilla
//! type layer of its villager type, and our clothing in its village's uniform colour, drawn in that order on one
//! tree. Pure: which sprite each pass draws and which parts it hides.

use super::face::face_sprite;
use super::mark::GuardLook;
use super::model::{HAT, PADS, QUIVER};
use super::worn::{self, Worn};

/// The uniform colours: a name, as the config and the texture name say it, and the tunic's colour.
pub const UNIFORMS: [(&str, [u8; 3]); 5] = [
    ("blue", [46, 74, 140]),
    ("red", [140, 40, 40]),
    ("green", [44, 104, 56]),
    ("brown", [104, 72, 42]),
    ("black", [40, 40, 46]),
];

/// The villager types vanilla has a type layer for.
const TYPES: [&str; 7] = ["desert", "jungle", "plains", "savanna", "snow", "swamp", "taiga"];

/// The vanilla villager skin, drawn by name (not shipped).
pub const SKIN: &str = "entity/villager/villager";

/// The vanilla type layer of villager type `variant`, plains for a type vanilla has none for.
pub fn type_sprite(variant: &str) -> String {
    let t = if TYPES.contains(&variant) { variant } else { "plains" };
    format!("entity/villager/type/{t}")
}

/// Our clothing in uniform colour `uniform`; the first colour for a name we have no texture for.
pub fn clothing_sprite(uniform: &str) -> String {
    let name = UNIFORMS
        .iter()
        .map(|(name, _)| *name)
        .find(|name| *name == uniform)
        .unwrap_or(UNIFORMS[0].0);
    format!("armed_villagers:entity/guard/clothing_{name}")
}

/// One pass: its sprite and the parts it hides.
#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    pub sprite: String,
    pub hidden: Vec<&'static str>,
}

/// Which extra parts show (`GuardRenderer`): the shoulder pads without a chestplate, the quiver with a bow or a
/// crossbow in the main hand.
pub fn extras(w: &Worn) -> (bool, bool) {
    let id = w.main.as_ref().and_then(worn::item_id);
    let quiver = matches!(id.as_deref(), Some("minecraft:bow" | "minecraft:crossbow"));
    (w.armour[1].is_none(), quiver)
}

/// The passes of a guard: the skin and the type layer without pads and quiver; when `near`, the clothing without the
/// hat (its place on the texture holds the quiver), with the pads and the quiver as [`extras`] says.
pub fn passes(look: &GuardLook, near: bool) -> Vec<Pass> {
    let (pads, quiver) = extras(&look.worn);
    let plain: Vec<&'static str> = PADS.iter().copied().chain([QUIVER]).collect();
    let mut clothing = vec![HAT];
    if !pads {
        clothing.extend(PADS);
    }
    if !quiver {
        clothing.push(QUIVER);
    }
    let mut out = vec![
        Pass {
            sprite: SKIN.to_owned(),
            hidden: plain.clone(),
        },
        Pass {
            sprite: type_sprite(&look.variant),
            hidden: plain,
        },
    ];
    if near {
        out.push(Pass {
            sprite: clothing_sprite(&look.uniform),
            hidden: clothing,
        });
        // the face over the head, under a helmet: the head alone, without its hat
        if let Some(sprite) = face_sprite(&look.face) {
            out.push(Pass {
                sprite,
                hidden: vec![HAT, "body", "right_arm", "left_arm", "right_leg", "left_leg"],
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{Compound, Tag};

    #[test]
    fn each_vanilla_type_has_its_layer_and_others_get_plains() {
        assert_eq!(type_sprite("snow"), "entity/villager/type/snow");
        assert_eq!(type_sprite("taiga"), "entity/villager/type/taiga");
        assert_eq!(type_sprite("mymod:moon"), "entity/villager/type/plains");
        assert_eq!(type_sprite(""), "entity/villager/type/plains");
    }

    #[test]
    fn a_uniform_we_have_no_texture_for_draws_the_first_colour() {
        assert_eq!(clothing_sprite("red"), "armed_villagers:entity/guard/clothing_red");
        assert_eq!(clothing_sprite("pink"), "armed_villagers:entity/guard/clothing_blue");
    }

    fn holding(item: &str) -> Compound {
        let mut held = Compound::new();
        held.insert("id".into(), Tag::String(item.into()));
        held
    }

    #[test]
    fn pads_and_the_quiver_show_only_in_the_clothing_pass() {
        let mut look = GuardLook {
            variant: "desert".into(),
            uniform: "green".into(),
            ..GuardLook::default()
        };
        assert_eq!(passes(&look, false).len(), 2, "no clothing far away");
        look.face = "plain".into();
        let [skin, kind, cloth] = <[Pass; 3]>::try_from(passes(&look, true)).unwrap();
        assert_eq!(skin.sprite, SKIN);
        assert_eq!(kind.sprite, "entity/villager/type/desert");
        assert_eq!(cloth.sprite, "armed_villagers:entity/guard/clothing_green");
        for p in [&skin, &kind] {
            assert!(PADS.iter().chain([&QUIVER]).all(|x| p.hidden.contains(x)));
            assert!(!p.hidden.contains(&HAT));
        }
        // no chestplate and a sword: pads shown, quiver hidden, the hat always hidden
        look.worn.main = Some(holding("minecraft:iron_sword"));
        assert_eq!(passes(&look, true)[2].hidden, [HAT, QUIVER]);
        // a chestplate and a crossbow: pads hidden, quiver shown
        look.worn.armour[1] = Some(worn::Armour::default());
        look.worn.main = Some(holding("minecraft:crossbow"));
        assert_eq!(passes(&look, true)[2].hidden, [HAT, PADS[0], PADS[1]]);
        // a face: a fourth pass with the head only
        look.face = "beard".into();
        let all = passes(&look, true);
        assert_eq!(all[3].sprite, "armed_villagers:entity/guard/face_beard");
        assert!(all[3].hidden.contains(&"body") && !all[3].hidden.contains(&"head"));
        assert_eq!(passes(&look, false).len(), 2);
    }
}
