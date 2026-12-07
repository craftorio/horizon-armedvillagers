//! The guard model (change `look-villager-skin`, design D5): the original Guard Villagers' humanoid shape
//! (seymourimadeit, MIT) laid out on the vanilla villager's 64 x 64 texture, so the vanilla villager skin, its type
//! layer and our clothing draw on one tree. Head, nose, hat, a 6 deep body and its robe, and legs are the
//! villager's numbers (read from the game's model data); each arm is the villager's sleeve and a hand box from the
//! crossed-arms bar. The robe grows 0.05, as vanilla's zombie villager. Shoulder pads and a quiver are parts that a
//! draw shows only in the clothing pass. Built and baked once, in the guest.

use mod_api::{CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, ModelPart, PartPose};

/// The texture's size, in texels: the vanilla villager's.
pub const TEXTURE: u32 = 64;

/// The parts a draw may hide, as paths: the pads, the quiver and the hat (the clothing's quiver lies on the hat's
/// place of the texture).
pub const PADS: [&str; 2] = ["left_arm/shoulderPad_right", "right_arm/shoulderPad_left"];
pub const QUIVER: &str = "body/quiver";
pub const HAT: &str = "head/hat";

/// An arm: the sleeve (44, 22) and the hand (44, 38), on the left side mirrored.
fn arm(x: f32, mirror: bool) -> CubeListBuilder {
    let none = CubeDeformation::NONE;
    let b = CubeListBuilder::create();
    let b = if mirror { b.mirror() } else { b };
    b.tex_offs(44, 22)
        .add_box_with([x, -2.0, -2.0], [4.0, 8.0, 4.0], none)
        .tex_offs(44, 38)
        .add_box_with([x, 6.0, -2.0], [4.0, 4.0, 4.0], none)
}

/// The guard's parts at their rest pose.
pub fn layer() -> LayerDefinition {
    let none = CubeDeformation::NONE;
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let head = mesh.add_or_replace_child(
        root,
        "head",
        CubeListBuilder::create()
            .tex_offs(0, 0)
            .add_box_with([-4.0, -11.0, -4.0], [8.0, 10.0, 8.0], none),
        PartPose::offset(0.0, 1.0, 0.0),
    );
    mesh.add_or_replace_child(
        head,
        "nose",
        CubeListBuilder::create()
            .tex_offs(24, 0)
            .add_box_with([-1.0, -1.0, -6.0], [2.0, 4.0, 2.0], none),
        PartPose::offset(0.0, -3.0, 0.0),
    );
    mesh.add_or_replace_child(
        head,
        "hat",
        CubeListBuilder::create().tex_offs(32, 0).add_box_with(
            [-4.0, -11.0, -4.0],
            [8.0, 10.0, 8.0],
            CubeDeformation::new(0.51),
        ),
        PartPose::ZERO,
    );
    let body = mesh.add_or_replace_child(
        root,
        "body",
        CubeListBuilder::create()
            .tex_offs(16, 20)
            .add_box_with([-4.0, 0.0, -3.0], [8.0, 12.0, 6.0], none),
        PartPose::ZERO,
    );
    mesh.add_or_replace_child(
        body,
        "jacket",
        CubeListBuilder::create().tex_offs(0, 38).add_box_with(
            [-4.0, 0.0, -3.0],
            [8.0, 20.0, 6.0],
            CubeDeformation::new(0.05),
        ),
        PartPose::ZERO,
    );
    mesh.add_or_replace_child(
        body,
        "quiver",
        CubeListBuilder::create()
            .tex_offs(32, 0)
            .add_box_with([-2.5, -2.0, 0.0], [5.0, 10.0, 5.0], none),
        PartPose::offset_and_rotation(0.5, 3.0, 3.3, 0.0, 0.0, 0.261_799_4),
    );
    let right_arm = mesh.add_or_replace_child(root, "right_arm", arm(-3.0, false), PartPose::offset(-5.0, 2.0, 0.0));
    let left_arm = mesh.add_or_replace_child(root, "left_arm", arm(-1.0, true), PartPose::offset(5.0, 2.0, 0.0));
    mesh.add_or_replace_child(
        left_arm,
        "shoulderPad_right",
        CubeListBuilder::create()
            .tex_offs(28, 46)
            .mirror()
            .add_box_with([0.0, 0.0, -3.0], [5.0, 3.0, 6.0], none),
        PartPose::offset_and_rotation(-0.5, -3.5, 0.0, 0.0, 0.0, 0.349_065_85),
    );
    mesh.add_or_replace_child(
        right_arm,
        "shoulderPad_left",
        CubeListBuilder::create()
            .tex_offs(28, 46)
            .add_box_with([-5.0, 0.0, -3.0], [5.0, 3.0, 6.0], none),
        PartPose::offset_and_rotation(0.5, -3.5, 0.0, 0.0, 0.0, -0.349_065_85),
    );
    for (name, x, mirror) in [("right_leg", -1.9, false), ("left_leg", 1.9, true)] {
        let b = CubeListBuilder::create();
        let b = if mirror { b.mirror() } else { b };
        mesh.add_or_replace_child(
            root,
            name,
            b.tex_offs(0, 22)
                .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], none),
            PartPose::offset(x, 12.0, 0.0),
        );
    }
    LayerDefinition::create(mesh, TEXTURE, TEXTURE)
}

/// The guard model, baked.
pub fn bake() -> ModelPart {
    layer().bake_root()
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
