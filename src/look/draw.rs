//! The layer on `minecraft:villager` that draws a guard (design D3): our model, its armour and the items in its
//! hands, in vanilla's model frame, so the death tilt and the bed come for free. A layer has no host: it reads the
//! cache the client tick filled.

use std::sync::{Arc, Mutex};

use mod_api::{
    BlockEntityDrawContext, EntityRenderLayer, EntityRenderState, ItemDisplayContext, ItemStack, LayerTarget,
    ModelPart, PartPose, PosedParts, RegisterEntityLayersEvent,
};

use super::cache;
use super::kept;
use super::pose::{self, Frame, Poses};
use super::worn::Worn;
use super::{VILLAGER, armour, model, variant_sprite, worn};

/// The original's guard scale (`GuardRenderer.scale`), the same as the villager's own; `model_frame` leaves it out.
const SCALE: f32 = 0.9375;
/// Where the feet are in the model frame, in blocks (+y down).
const FEET: f32 = 1.501;
/// The body's tint while hurt or dying: the layer gets no red overlay of its own, so the tint stands in for
/// vanilla's (`OverlayTexture`, 30% red). Armour and items stay as they are, as in vanilla.
const HURT: u32 = 0xFF_8080;

/// The tint of the guard's body: red while `hurt`.
fn body_tint(hurt: bool) -> u32 {
    if hurt { HURT } else { 0xFF_FFFF }
}

/// The guard model in its four forms (`model::bake`) and the four armour trees, baked once on the first draw.
struct Models {
    body: [ModelPart; 4],
    armour: [ModelPart; 4],
}

static MODELS: Mutex<Option<Models>> = Mutex::new(None);

fn set(root: &mut ModelPart, name: &str, pose: PartPose) {
    if let Some(part) = root.get_child_mut(name) {
        part.load_pose(pose);
    }
}

/// Puts `p` on the top parts of `root` that it has.
pub fn apply(root: &mut ModelPart, p: &Poses) {
    set(root, "head", p.head);
    set(root, "body", p.body);
    set(root, "right_arm", p.right_arm);
    set(root, "left_arm", p.left_arm);
    set(root, "right_leg", p.right_leg);
    set(root, "left_leg", p.left_leg);
}

/// The body's parts a draw may hide: the shoulder pads and the quiver.
pub const EXTRA: [&str; 3] = [
    "left_arm/shoulderPad_right",
    "right_arm/shoulderPad_left",
    "body/quiver",
];

/// The parts of [`EXTRA`] hidden in a draw with `pads` and `quiver` as [`extras`] says.
fn hidden(pads: bool, quiver: bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !pads {
        out.extend(&EXTRA[..2]);
    }
    if !quiver {
        out.push(EXTRA[2]);
    }
    out
}

/// Which extra parts show (`GuardRenderer`): the shoulder pads without a chestplate, the quiver with a bow or a
/// crossbow in the main hand.
fn extras(w: &Worn) -> (bool, bool) {
    let id = w.main.as_ref().and_then(worn::item_id);
    let quiver = matches!(id.as_deref(), Some("minecraft:bow" | "minecraft:crossbow"));
    (w.armour[1].is_none(), quiver)
}

/// `ModelPart.translateAndRotate`: into an arm's frame.
fn into_part(d: &mut dyn BlockEntityDrawContext, p: &PartPose) {
    d.translate([p.x / 16.0, p.y / 16.0, p.z / 16.0]);
    let o = [0.0; 3];
    d.rotate_about([0.0, 0.0, 1.0], p.z_rot.to_degrees(), o);
    d.rotate_about([0.0, 1.0, 0.0], p.y_rot.to_degrees(), o);
    d.rotate_about([1.0, 0.0, 0.0], p.x_rot.to_degrees(), o);
}

/// `ItemInHandLayer`: `stack` in the hand at the end of `arm`.
fn held(d: &mut dyn BlockEntityDrawContext, arm: &PartPose, left: bool, stack: &ItemStack, seed: i32) {
    d.push();
    into_part(d, arm);
    let o = [0.0; 3];
    d.rotate_about([1.0, 0.0, 0.0], -90.0, o);
    d.rotate_about([0.0, 1.0, 0.0], 180.0, o);
    d.translate([if left { -1.0 } else { 1.0 } / 16.0, 0.125, -0.625]);
    let hand = if left {
        ItemDisplayContext::ThirdPersonLeftHand
    } else {
        ItemDisplayContext::ThirdPersonRightHand
    };
    d.item(stack, hand, None, seed);
    d.pop();
}

struct GuardLayer;

impl EntityRenderLayer for GuardLayer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        _parts: Option<&PosedParts>,
        d: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(living) = entity.living else {
            return Ok(());
        };
        if living.is_baby {
            return Ok(());
        }
        let Some(g) = cache::drawn(entity.id, d.animation_time()) else {
            return Ok(());
        };
        let poses = pose::pose(&Frame {
            head_yaw: living.y_rot,
            head_pitch: living.x_rot,
            walk_pos: living.walk_animation_pos,
            walk_speed: living.walk_animation_speed,
            age: entity.age,
            attack: g.attack,
            aggressive: g.look.aggressive,
            main_item: g.main.is_some(),
            off_item: g.off.is_some(),
        });
        let (pads, quiver) = extras(&g.look.worn);
        d.model_frame();
        d.translate([0.0, FEET, 0.0]);
        d.scale([SCALE; 3]);
        d.translate([0.0, -FEET, 0.0]);
        let tint = body_tint(living.has_red_overlay);
        let sprite = variant_sprite(&g.look.variant);
        if let Some(h) = kept::handles() {
            d.kept_model(
                h.body.model,
                &h.body.parts.overrides(&poses, &hidden(pads, quiver)),
                &sprite,
                tint,
            );
            armour::draw_kept(&h.armour, &poses, &g.look.worn, d);
        } else {
            let mut models = MODELS.lock().unwrap_or_else(|p| p.into_inner());
            let m = models.get_or_insert_with(|| Models {
                body: model::bake(),
                armour: armour::bake(),
            });
            let body = &mut m.body[usize::from(pads) * 2 + usize::from(quiver)];
            apply(body, &poses);
            d.model_part(body, &sprite, tint);
            armour::draw(&mut m.armour, &poses, &g.look.worn, d);
        }
        let seed = entity.id as i32;
        if let Some(stack) = &g.main {
            held(d, &poses.right_arm, false, stack, seed);
        }
        if let Some(stack) = &g.off {
            held(d, &poses.left_arm, true, stack, seed + 1);
        }
        Ok(())
    }
}

/// `register_entity_layers`: our layer on the villager.
pub fn register(event: &mut RegisterEntityLayersEvent<'_>) {
    let _ = event
        .layers
        .add(LayerTarget::Entity(VILLAGER.to_owned()), Arc::new(GuardLayer));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hurt_guard_is_tinted_red_and_a_well_one_is_not() {
        assert_eq!(body_tint(false), 0xFF_FFFF);
        let red = body_tint(true);
        assert_eq!(red >> 16, 0xFF);
        assert!((red >> 8) & 0xFF < 0xFF && red & 0xFF < 0xFF);
    }

    #[test]
    fn a_draw_hides_the_pads_and_the_quiver_it_does_not_show() {
        assert_eq!(hidden(true, true), Vec::<&str>::new());
        assert_eq!(hidden(false, true), EXTRA[..2]);
        assert_eq!(hidden(true, false), ["body/quiver"]);
        assert_eq!(hidden(false, false), EXTRA);
    }

    #[test]
    fn pads_show_without_a_chestplate_and_the_quiver_with_a_bow() {
        let mut w = Worn::default();
        assert_eq!(extras(&w), (true, false));
        w.armour[1] = Some(worn::Armour::default());
        let mut held = mod_api::Compound::new();
        held.insert("id".into(), mod_api::Tag::String("minecraft:crossbow".into()));
        w.main = Some(held.clone());
        assert_eq!(extras(&w), (false, true));
        held.insert("id".into(), mod_api::Tag::String("minecraft:iron_sword".into()));
        w.main = Some(held);
        assert_eq!(extras(&w), (false, false));
    }
}
