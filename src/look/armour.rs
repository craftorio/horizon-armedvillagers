//! The guard's armour (design D5): vanilla's own zombie villager armour layers, baked by name from the game's model
//! data (`minecraft:zombie_villager#helmet`, `#chestplate`, `#leggings`, `#boots`). They are cut for the villager's
//! head (10 tall) and 6 deep body, as our guard model is, and they use vanilla's armour textures, dye and glint
//! (`worn::layers`). No armour mesh of our own is built here.
//!
//! Our clothing has an outer layer (design D5, the coat 0.25 over the body, 6.5 deep). Vanilla's chestplate body is
//! 6.2 deep, so the coat would show through its front and back and flicker. The chestplate's body is therefore drawn
//! a tenth deeper ([`CHEST_DEPTH`]); the other pieces lie outside the outer layer as they are.
//!
//! Our head turns about y 1 (`model.rs`, the head box -11..-1), vanilla's villager head about y 0 (box -10..0): the
//! same place in the world. The helmet is cut for vanilla's pivot (its box -11..-1 is one texel above the head),
//! so drawn with our head's pose it sat one texel low: its top on the head's top, and the hat (0.51 out) through it.
//! The helmet's head is therefore moved up by [`HEAD_PIVOT`] in its own frame ([`fit_helmet`]), where vanilla has it.

use mod_api::{BlockEntityDrawContext, ClientHost, ModelPart};

use super::draw::apply;
use super::kept::Kept;
use super::pose::Poses;
use super::worn::{self, Worn};

/// The vanilla layers of the four slots, head to feet.
pub const LAYERS: [&str; 4] = [
    "minecraft:zombie_villager#helmet",
    "minecraft:zombie_villager#chestplate",
    "minecraft:zombie_villager#leggings",
    "minecraft:zombie_villager#boots",
];

/// How much deeper the chestplate's body is drawn (a scale on z, about the body's middle): vanilla's body is
/// 6.2 deep (+-3.1), the coat 6.5 (+-3.25); +-3.41 clears it by 0.16 texel.
pub const CHEST_DEPTH: f32 = 1.1;

/// How far our head's pivot is below vanilla's villager head's, in texels (`model.rs`, `pose::REST`).
pub const HEAD_PIVOT: f32 = 1.0;

/// Puts the helmet's head where vanilla has it on our head: its boxes, and the parts in it, [`HEAD_PIVOT`] higher in
/// the head's frame. So it turns with the head about our pivot and lies 1 texel above the head's top, 0.49 above
/// the hat, as on vanilla's zombie villager.
pub fn fit_helmet(tree: &mut ModelPart) {
    let Some(head) = tree.get_child_mut("head") else { return };
    for p in &mut head.polygons {
        for v in &mut p.vertices {
            v.pos[1] -= HEAD_PIVOT;
        }
    }
    for (_, child) in head.children_mut() {
        child.y -= HEAD_PIVOT;
    }
}

/// The poses a slot's tree is drawn with: the guard's, with the chestplate's body a little deeper.
pub fn slot_poses(slot: usize, poses: &Poses) -> Poses {
    let mut p = *poses;
    if slot == 1 {
        p.body.z_scale = CHEST_DEPTH;
    }
    p
}

/// The four armour trees, baked from the game's layers, the helmet fitted to our head; an error that names the
/// layer the game has none for.
pub fn bake(host: &dyn ClientHost) -> Result<[ModelPart; 4], String> {
    let mut trees = Vec::with_capacity(4);
    for name in LAYERS {
        trees.push(
            host.bake_layer(name)
                .ok_or_else(|| format!("the game has no model layer {name}"))?,
        );
    }
    fit_helmet(&mut trees[0]);
    trees.try_into().map_err(|_| "four armour trees".to_owned())
}

/// Draws each armour piece of `worn` on the guard posed as `poses`, with its glint, by trees sent whole (when the
/// game keeps no model).
pub fn draw(trees: &mut [ModelPart; 4], poses: &Poses, worn: &Worn, d: &mut dyn BlockEntityDrawContext) {
    for (i, piece) in worn.armour.iter().enumerate() {
        let Some(piece) = piece else { continue };
        let tree = &mut trees[i];
        apply(tree, &slot_poses(i, poses));
        for (n, layer) in worn::layers(piece, i == 2).iter().enumerate() {
            let glint = piece.foil && n == 0;
            if glint {
                d.set_glint(true);
            }
            d.model_part(tree, &layer.sprite, layer.tint);
            if glint {
                d.set_glint(false);
            }
        }
    }
}

/// Draws each armour piece of `worn` by the kept armour trees, posed as `poses`, with its glint.
pub fn draw_kept(trees: &[Kept; 4], poses: &Poses, worn: &Worn, d: &mut dyn BlockEntityDrawContext) {
    for (i, piece) in worn.armour.iter().enumerate() {
        let Some(piece) = piece else { continue };
        let kept = &trees[i];
        let parts = kept.parts.overrides(&slot_poses(i, poses), &[]);
        for (n, layer) in worn::layers(piece, i == 2).iter().enumerate() {
            let glint = piece.foil && n == 0;
            if glint {
                d.set_glint(true);
            }
            d.kept_model(kept.model, &parts, &layer.sprite, layer.tint);
            if glint {
                d.set_glint(false);
            }
        }
    }
}

#[cfg(test)]
#[path = "armour_tests.rs"]
mod tests;
