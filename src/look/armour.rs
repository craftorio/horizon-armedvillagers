//! The guard's armour (design D5): the original's armour mesh (`GuardArmorModel`: a humanoid with its head box at
//! y -10, so it fits the guard's taller villager head), 0.5 texels larger for the leggings, 1.1 for the chestplate's
//! body and the boots (vanilla's zombie villager numbers, over the robe) and 1.0 for the rest, on
//! the 64 x 32 armour textures. One small tree for each slot, with only the parts that slot shows, so a frame sends
//! no part it does not draw (design D8).

use mod_api::{
    BlockEntityDrawContext, CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, ModelPart, PartPose,
};

use super::draw::apply;
use super::kept::Kept;
use super::pose::Poses;
use super::worn::{self, Worn};

/// The parts each armour slot shows (vanilla's `ADULT_ARMOR_PARTS_PER_SLOT`): head, chest, legs, feet.
pub const PARTS: [&[&str]; 4] = [
    &["head"],
    &["body", "right_arm", "left_arm"],
    &["body", "right_leg", "left_leg"],
    &["right_leg", "left_leg"],
];

/// How far each slot's boxes grow: the leggings are the inner layer.
const GROW: [f32; 4] = [1.0, 1.0, 0.5, 1.0];

/// How far part `name` of slot `i` grows. As vanilla's zombie villager armour: the chestplate's body and the boots
/// grow 1.1, so they lie over the villager body's robe (6 deep, grown 0.05) and do not flicker against it.
fn grow(i: usize, name: &str) -> f32 {
    match (i, name) {
        (1, "body") | (3, _) => 1.1,
        _ => GROW[i],
    }
}

fn add(mesh: &mut MeshDefinition, name: &str, grow: CubeDeformation) {
    let root = mesh.root();
    let (cubes, pose) = match name {
        "head" => (
            CubeListBuilder::create()
                .tex_offs(0, 0)
                .add_box_with([-4.0, -10.0, -4.0], [8.0, 8.0, 8.0], grow),
            PartPose::ZERO,
        ),
        "body" => (
            CubeListBuilder::create()
                .tex_offs(16, 16)
                .add_box_with([-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], grow),
            PartPose::ZERO,
        ),
        "right_arm" => (
            CubeListBuilder::create()
                .tex_offs(40, 16)
                .add_box_with([-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], grow),
            PartPose::offset(-5.0, 2.0, 0.0),
        ),
        "left_arm" => (
            CubeListBuilder::create().tex_offs(40, 16).mirror().add_box_with(
                [-1.0, -2.0, -2.0],
                [4.0, 12.0, 4.0],
                grow,
            ),
            PartPose::offset(5.0, 2.0, 0.0),
        ),
        "right_leg" => (
            CubeListBuilder::create()
                .tex_offs(0, 16)
                .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], grow),
            PartPose::offset(-1.9, 12.0, 0.0),
        ),
        _ => (
            CubeListBuilder::create()
                .tex_offs(0, 16)
                .mirror()
                .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], grow),
            PartPose::offset(1.9, 12.0, 0.0),
        ),
    };
    let part = mesh.add_or_replace_child(root, name, cubes, pose);
    if name == "head" {
        // the helmet's outer layer (`hat`), at the helmet's own height
        mesh.add_or_replace_child(
            part,
            "hat",
            CubeListBuilder::create().tex_offs(32, 0).add_box_with(
                [-4.0, -10.0, -4.0],
                [8.0, 8.0, 8.0],
                grow.extend(0.5),
            ),
            PartPose::ZERO,
        );
    }
}

/// The armour tree of slot `i` (0 head to 3 feet).
pub fn layer(i: usize) -> LayerDefinition {
    let mut mesh = MeshDefinition::new();
    for name in PARTS[i] {
        add(&mut mesh, name, CubeDeformation::new(grow(i, name)));
    }
    LayerDefinition::create(mesh, 64, 32)
}

/// The four armour trees, baked.
pub fn bake() -> [ModelPart; 4] {
    [0, 1, 2, 3].map(|i| layer(i).bake_root())
}

/// Draws each armour piece of `worn` on the guard posed as `poses`, with its glint.
pub fn draw(trees: &mut [ModelPart; 4], poses: &Poses, worn: &Worn, d: &mut dyn BlockEntityDrawContext) {
    for (i, piece) in worn.armour.iter().enumerate() {
        let Some(piece) = piece else { continue };
        let tree = &mut trees[i];
        apply(tree, poses);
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
        let parts = kept.parts.overrides(poses, &[]);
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
mod tests {
    use super::*;

    fn names(part: &ModelPart) -> Vec<&str> {
        part.children().map(|(n, _)| n).collect()
    }

    #[test]
    fn each_slot_shows_only_its_parts() {
        let trees = bake();
        assert_eq!(names(&trees[0]), ["head"]);
        assert_eq!(names(trees[0].get_child("head").unwrap()), ["hat"]);
        assert_eq!(names(&trees[1]), ["body", "right_arm", "left_arm"]);
        assert_eq!(names(&trees[2]), ["body", "right_leg", "left_leg"]);
        assert_eq!(names(&trees[3]), ["right_leg", "left_leg"]);
    }

    /// The chestplate's body lies over the robe, the robe over the villager body (design D5).
    #[test]
    fn the_chestplate_is_deeper_than_the_robe() {
        let depth = |p: &ModelPart| {
            let zs = p.polygons.iter().flat_map(|f| f.vertices.iter().map(|v| v.pos[2]));
            zs.fold(f32::MIN, f32::max)
        };
        let guard = super::super::model::bake();
        let body = guard.get_child("body").unwrap();
        let robe = depth(body.get_child("jacket").unwrap());
        let chest = depth(bake()[1].get_child("body").unwrap());
        assert!(chest > robe && robe > depth(body), "{chest} {robe}");
    }

    #[test]
    fn the_leggings_lie_closer_than_the_boots() {
        let trees = bake();
        let width = |t: &ModelPart| {
            let leg = t.get_child("right_leg").unwrap();
            let xs = leg.polygons.iter().flat_map(|p| p.vertices.iter().map(|v| v.pos[0]));
            let (lo, hi) = xs.fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
            hi - lo
        };
        assert!(width(&trees[2]) < width(&trees[3]));
    }
}
