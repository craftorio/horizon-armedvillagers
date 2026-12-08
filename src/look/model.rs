//! The guard model (change `look-villager-skin`, design D5): the original Guard Villagers' humanoid shape
//! (seymourimadeit, MIT) laid out on the vanilla villager's 64 x 64 texture, so the vanilla villager skin, its type
//! layer and our clothing draw on one tree. Head, nose, hat, a 6 deep body and legs are the
//! villager's numbers (read from the game's model data); each arm is the villager's sleeve and a hand box from the
//! crossed-arms bar. There is no robe, as on the original guard (the owner, 2026-12-08): the coat's skirt is
//! painted on the legs. A quiver is a part that a draw shows only
//! in the clothing pass; the shoulder pads are only painted on the clothing's sleeves (the owner, 2026-12-08).
//! Built and baked once, in the guest.

use mod_api::{CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, ModelPart, PartPose};

/// The texture's size, in texels: the vanilla villager's.
pub const TEXTURE: u32 = 64;

/// The parts a draw may hide, as paths: the quiver and the hat (the clothing's quiver lies on the hat's place of the
/// texture).
pub const QUIVER: &str = "body/quiver";
/// The clothing's outer layer, as a player skin's second layer (the owner, 2026-12-08): a copy of the body and each
/// leg grown 0.25 and of each sleeve grown 0.5 (so the shoulders read as wide as the reference), on the robe's free
/// place of the texture (jacket 0..28 x 38..56, legs 28..44 x 46..62, sleeves 44..60 x 46..58). Drawn only in the clothing pass; the hair lies on the hat (+0.51).
pub const OUTER: [&str; 5] = [
    "body/coat",
    "right_arm/sleeve",
    "left_arm/sleeve",
    "right_leg/pants",
    "left_leg/pants",
];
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
    let outer = CubeDeformation::new(0.25);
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
        "quiver",
        CubeListBuilder::create()
            .tex_offs(32, 0)
            .add_box_with([-2.5, -2.0, 0.0], [5.0, 10.0, 5.0], none),
        PartPose::offset_and_rotation(0.5, 3.0, 3.3, 0.0, 0.0, 0.261_799_4),
    );
    mesh.add_or_replace_child(
        body,
        "coat",
        CubeListBuilder::create()
            .tex_offs(0, 38)
            .add_box_with([-4.0, 0.0, -3.0], [8.0, 12.0, 6.0], outer),
        PartPose::ZERO,
    );
    for (name, x, mirror, at) in [("right_arm", -3.0, false, -5.0), ("left_arm", -1.0, true, 5.0)] {
        let part = mesh.add_or_replace_child(root, name, arm(x, mirror), PartPose::offset(at, 2.0, 0.0));
        let b = CubeListBuilder::create();
        let b = if mirror { b.mirror() } else { b };
        mesh.add_or_replace_child(
            part,
            "sleeve",
            b.tex_offs(44, 46)
                .add_box_with([x, -2.0, -2.0], [4.0, 8.0, 4.0], CubeDeformation::new(0.5)),
            PartPose::ZERO,
        );
    }
    for (name, x, mirror) in [("right_leg", -1.9, false), ("left_leg", 1.9, true)] {
        let builder = || {
            let b = CubeListBuilder::create();
            if mirror { b.mirror() } else { b }
        };
        let leg = mesh.add_or_replace_child(
            root,
            name,
            builder()
                .tex_offs(0, 22)
                .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], none),
            PartPose::offset(x, 12.0, 0.0),
        );
        mesh.add_or_replace_child(
            leg,
            "pants",
            builder()
                .tex_offs(28, 46)
                .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], outer),
            PartPose::ZERO,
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
