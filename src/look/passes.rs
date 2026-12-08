//! The guard's texture passes (change `look-villager-skin`, design D6): the vanilla villager skin, the vanilla
//! type layer of its villager type, and our clothing in its villager type's colour, drawn in that order on one
//! tree. Pure: which sprite each pass draws and which parts it hides.

use super::face::head_sprite;
use super::mark::GuardLook;
use super::model::{HAT, OUTER};

/// The villager types vanilla has a type layer for.
pub const TYPES: [&str; 7] = ["desert", "jungle", "plains", "savanna", "snow", "swamp", "taiga"];

/// The vanilla villager skin, drawn by name (not shipped).
pub const SKIN: &str = "entity/villager/villager";

/// The vanilla type layer of villager type `variant`, plains for a type vanilla has none for.
pub fn type_sprite(variant: &str) -> String {
    let t = if TYPES.contains(&variant) { variant } else { "plains" };
    format!("entity/villager/type/{t}")
}

/// Our clothing for villager type `variant`: the same coat in the colour of the type's robe (the owner,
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

/// The passes of a guard: the skin and the type layer without the clothing's outer layer; when `near`, the clothing
/// with its outer layer, without the hat (the head pass draws it); and the head pass (the face on the head, the hair
/// on the hat).
pub fn passes(look: &GuardLook, near: bool) -> Vec<Pass> {
    let plain: Vec<&'static str> = OUTER.to_vec();
    let clothing = vec![HAT];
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

    #[test]
    fn the_clothing_pass_comes_third_and_has_the_outer_layer() {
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
            assert!(
                OUTER.iter().all(|o| p.hidden.contains(o)),
                "no outer layer in the vanilla passes"
            );
            assert!(!p.hidden.contains(&HAT));
        }
        // the hat is hidden in the clothing pass, whatever the guard holds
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
