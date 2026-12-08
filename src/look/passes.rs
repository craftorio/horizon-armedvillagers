//! The guard's texture passes (change `look-villager-skin`, design D6): the vanilla villager skin, the vanilla
//! type layer of its villager type, and our clothing tinted by its villager type, drawn in that order on one
//! tree. Pure: which sprite each pass draws and which parts it hides.

use super::face::head_sprite;
use super::mark::GuardLook;
use super::model::{HAT, OUTER, QUIVER};
use super::worn::{self, Worn};

/// The villager types vanilla has a type layer for.
pub const TYPES: [&str; 7] = ["desert", "jungle", "plains", "savanna", "snow", "swamp", "taiga"];

/// The vanilla villager skin, drawn by name (not shipped).
pub const SKIN: &str = "entity/villager/villager";

/// The vanilla type layer of villager type `variant`, plains for a type vanilla has none for.
pub fn type_sprite(variant: &str) -> String {
    let t = if TYPES.contains(&variant) { variant } else { "plains" };
    format!("entity/villager/type/{t}")
}

/// Our clothing for villager type `variant`: the same coat, its cloth tinted a little by type (the owner,
/// 2026-12-08); plains for a type vanilla has none for.
pub fn clothing_sprite(variant: &str) -> String {
    let t = if TYPES.contains(&variant) { variant } else { "plains" };
    format!("armed_villagers:entity/guard/clothing_{t}")
}

/// One pass: its sprite and the parts it hides.
#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    pub sprite: String,
    pub hidden: Vec<&'static str>,
}

/// Whether the quiver shows (`GuardRenderer`): with a bow or a crossbow in the main hand. The shoulder pads are
/// painted on the clothing's sleeves, so a chestplate covers them as it covers the sleeves.
pub fn quiver(w: &Worn) -> bool {
    let id = w.main.as_ref().and_then(worn::item_id);
    matches!(id.as_deref(), Some("minecraft:bow" | "minecraft:crossbow"))
}

/// The passes of a guard: the skin and the type layer without the quiver and the clothing's outer layer; when
/// `near`, the clothing with its outer layer, without the hat (its place on the texture holds the quiver), with the
/// quiver as [`quiver`] says; and the head pass (the face on the head, the hair on the hat).
pub fn passes(look: &GuardLook, near: bool) -> Vec<Pass> {
    let plain: Vec<&'static str> = [QUIVER].into_iter().chain(OUTER).collect();
    let mut clothing = vec![HAT];
    if !quiver(&look.worn) {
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
            sprite: clothing_sprite(&look.variant),
            hidden: clothing,
        });
        // the face on the head and the hair on the hat, under a helmet: the head alone
        if let Some(sprite) = head_sprite(&look.hair, &look.face) {
            out.push(Pass {
                sprite,
                hidden: vec!["body", "right_arm", "left_arm", "right_leg", "left_leg"],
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
    fn each_type_has_its_clothing_and_others_get_plains() {
        assert_eq!(clothing_sprite("snow"), "armed_villagers:entity/guard/clothing_snow");
        assert_eq!(
            clothing_sprite("mymod:moon"),
            "armed_villagers:entity/guard/clothing_plains"
        );
    }

    fn holding(item: &str) -> Compound {
        let mut held = Compound::new();
        held.insert("id".into(), Tag::String(item.into()));
        held
    }

    #[test]
    fn the_quiver_shows_only_in_the_clothing_pass() {
        let mut look = GuardLook {
            variant: "desert".into(),
            ..GuardLook::default()
        };
        assert_eq!(passes(&look, false).len(), 2, "no clothing far away");
        look.face = "plain".into();
        look.hair = "bald".into();
        let [skin, kind, cloth] = <[Pass; 3]>::try_from(passes(&look, true)).unwrap();
        assert_eq!(skin.sprite, SKIN);
        assert_eq!(kind.sprite, "entity/villager/type/desert");
        assert_eq!(cloth.sprite, "armed_villagers:entity/guard/clothing_desert");
        for p in [&skin, &kind] {
            assert!(p.hidden.contains(&QUIVER));
            assert!(
                OUTER.iter().all(|o| p.hidden.contains(o)),
                "no outer layer in the vanilla passes"
            );
            assert!(!p.hidden.contains(&HAT));
        }
        // a sword: the quiver hidden, the hat always hidden
        look.worn.main = Some(holding("minecraft:iron_sword"));
        assert_eq!(passes(&look, true)[2].hidden, [HAT, QUIVER]);
        // a crossbow: the quiver shown
        look.worn.armour[1] = Some(worn::Armour::default());
        look.worn.main = Some(holding("minecraft:crossbow"));
        assert_eq!(passes(&look, true)[2].hidden, [HAT]);
        // a patch: a fourth pass with the head only
        look.face = "patch".into();
        look.hair = "bald".into();
        let all = passes(&look, true);
        assert_eq!(all[3].sprite, "armed_villagers:entity/guard/head_bald_patch");
        assert!(all[3].hidden.contains(&"body") && !all[3].hidden.contains(&"head"));
        assert!(!all[3].hidden.contains(&HAT), "the hair lies on the hat");
        assert!(
            !all[2].hidden.iter().any(|h| OUTER.contains(h)),
            "the clothing has its outer layer"
        );
        assert_eq!(passes(&look, false).len(), 2);
    }
}
