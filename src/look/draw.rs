//! The layer on `minecraft:villager` that draws a guard (design D3): our model in texture passes (the vanilla skin,
//! its type layer, our clothing and the head, `passes`), its armour (vanilla's zombie villager layers) and the items
//! in its hands, in vanilla's model frame, so the death tilt and the bed come for free. A layer has no host: it reads the
//! cache the client tick filled.

use std::sync::{Arc, Mutex};

use mod_api::{
    BlockEntityDrawContext, EntityRenderLayer, EntityRenderState, ItemDisplayContext, ItemStack, LayerTarget,
    ModelPart, PartPose, Pose, PosedParts, RegisterEntityLayersEvent,
};

use super::cache;
use super::kept;
use super::passes::{self, Pass};
use super::pose::{self, Frame, Poses};
use super::{VILLAGER, armour, model};

/// The villager's own scale (vanilla's villager renderer); `model_frame` leaves it out.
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

/// Whether a guard lies in a bed: the game says `Sleeping` or gives the bed's direction.
fn is_asleep(pose: Pose, in_bed: bool) -> bool {
    pose == Pose::Sleeping || in_bed
}

/// The guard model and the four armour trees, baked once on the first draw that has no kept models.
struct Models {
    body: ModelPart,
    armour: Option<[ModelPart; 4]>,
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

/// The body's parts a draw may hide: the hat and the clothing's outer layer.
pub const EXTRA: [&str; 6] = [
    model::HAT,
    model::OUTER[0],
    model::OUTER[1],
    model::OUTER[2],
    model::OUTER[3],
    model::OUTER[4],
];

/// A copy of `tree` with the parts at `hidden` not shown (the draw with `model_part`, when the game keeps no model).
fn with_hidden(tree: &ModelPart, hidden: &[&str]) -> ModelPart {
    let mut copy = tree.clone();
    for path in hidden {
        let mut part = Some(&mut copy);
        for name in path.split('/') {
            part = part.and_then(|p| p.get_child_mut(name));
        }
        if let Some(part) = part {
            part.visible = false;
        }
    }
    copy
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
fn held(d: &mut dyn BlockEntityDrawContext, arm: &PartPose, left: bool, stack: &ItemStack, tilt: f32, seed: i32) {
    d.push();
    into_part(d, arm);
    let o = [0.0; 3];
    d.rotate_about([1.0, 0.0, 0.0], -90.0, o);
    d.rotate_about([0.0, 1.0, 0.0], 180.0, o);
    d.translate([if left { -1.0 } else { 1.0 } / 16.0, 0.125, -0.625]);
    d.rotate_about([1.0, 0.0, 0.0], -tilt, o);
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
        let asleep = is_asleep(living.pose, living.bed_orientation.is_some());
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
            sleeping: asleep,
            eat: g.eat,
            eat_ticks: g.eat_ticks,
        });
        d.model_frame();
        d.translate([0.0, FEET, 0.0]);
        d.scale([SCALE; 3]);
        d.translate([0.0, -FEET, 0.0]);
        let tint = body_tint(living.has_red_overlay);
        let passes: Vec<Pass> = passes::passes(&g.look, g.near);
        if let Some(h) = kept::handles() {
            for p in &passes {
                let parts = h.body.parts.overrides(&poses, &p.hidden);
                d.kept_model(h.body.model, &parts, &p.sprite, tint);
            }
            if let Some(trees) = &h.armour {
                armour::draw_kept(trees, &poses, &g.look.worn, d);
            }
        } else {
            let mut models = MODELS.lock().unwrap_or_else(|p| p.into_inner());
            let m = models.get_or_insert_with(|| Models {
                body: model::bake(),
                armour: kept::fallback_armour(),
            });
            apply(&mut m.body, &poses);
            for p in &passes {
                d.model_part(&with_hidden(&m.body, &p.hidden), &p.sprite, tint);
            }
            if let Some(trees) = &mut m.armour {
                armour::draw(trees, &poses, &g.look.worn, d);
            }
        }
        // a sleeper keeps its sword and shield out of the bed: they are not drawn
        if asleep {
            return Ok(());
        }
        let seed = entity.id as i32;
        if let Some(stack) = &g.main {
            held(
                d,
                &poses.right_arm,
                false,
                stack,
                pose::weapon_tilt(poses.right_arm.x_rot),
                seed,
            );
        }
        if let Some(stack) = &g.off {
            held(d, &poses.left_arm, true, stack, 0.0, seed + 1);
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
    fn a_guard_in_a_bed_is_asleep_by_pose_or_by_bed() {
        assert!(is_asleep(Pose::Sleeping, false));
        assert!(is_asleep(Pose::Standing, true));
        assert!(!is_asleep(Pose::Standing, false));
        assert!(!is_asleep(Pose::Crouching, false));
    }

    #[test]
    fn a_hurt_guard_is_tinted_red_and_a_well_one_is_not() {
        assert_eq!(body_tint(false), 0xFF_FFFF);
        let red = body_tint(true);
        assert_eq!(red >> 16, 0xFF);
        assert!((red >> 8) & 0xFF < 0xFF && red & 0xFF < 0xFF);
    }

    #[test]
    fn a_part_hidden_by_path_draws_nothing_and_the_tree_keeps_it() {
        let tree = model::bake();
        let copy = with_hidden(&tree, &[model::HAT, model::OUTER[0], "nope/none"]);
        assert!(!copy.get_child("head").unwrap().get_child("hat").unwrap().visible);
        assert!(!copy.get_child("body").unwrap().get_child("coat").unwrap().visible);
        assert!(copy.get_child("body").unwrap().visible);
        assert!(tree.get_child("head").unwrap().get_child("hat").unwrap().visible);
    }
}
