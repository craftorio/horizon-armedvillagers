//! The guard model (design D4): the geometry of the original Guard Villagers' `GuardModel.createBodyLayer`
//! (seymourimadeit, MIT), rebuilt with the mod API's builders. A humanoid body with a villager head, nose and hat,
//! arms with shoulder pads, and a quiver on the back. Texture 128 x 128. Built and baked once, in the guest.

use mod_api::{CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, ModelPart, PartPose};

/// The texture's size, in texels.
pub const TEXTURE: u32 = 128;

/// The guard's parts, at their rest pose; the shoulder pads and the quiver only when asked for, so a frame sends
/// no part it hides (design D8).
pub fn layer(pads: bool, quiver: bool) -> LayerDefinition {
    let none = CubeDeformation::NONE;
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let body = mesh.add_or_replace_child(
        root,
        "body",
        CubeListBuilder::create().tex_offs(52, 50).add_box_with(
            [-4.0, 0.0, -2.0],
            [8.0, 12.0, 4.0],
            CubeDeformation::new(0.25),
        ),
        PartPose::ZERO,
    );
    let head = mesh.add_or_replace_child(
        root,
        "head",
        CubeListBuilder::create()
            .tex_offs(49, 99)
            .add_box_with([-4.0, -11.0, -4.0], [8.0, 10.0, 8.0], none),
        PartPose::offset(0.0, 1.0, 0.0),
    );
    let right_arm = mesh.add_or_replace_child(
        root,
        "right_arm",
        CubeListBuilder::create()
            .tex_offs(32, 75)
            .mirror()
            .add_box_with([-3.0, -2.0, -2.0], [4.0, 12.0, 4.0], none),
        PartPose::offset(-5.0, 2.0, 0.0),
    );
    let left_arm = mesh.add_or_replace_child(
        root,
        "left_arm",
        CubeListBuilder::create()
            .tex_offs(33, 48)
            .add_box_with([-1.0, -2.0, -2.0], [4.0, 12.0, 4.0], none),
        PartPose::offset(5.0, 2.0, 0.0),
    );
    if quiver {
        mesh.add_or_replace_child(
            body,
            "quiver",
            CubeListBuilder::create()
                .tex_offs(100, 0)
                .add_box_with([-2.5, -2.0, 0.0], [5.0, 10.0, 5.0], none),
            PartPose::offset_and_rotation(0.5, 3.0, 2.3, 0.0, 0.0, 0.261_799_4),
        );
    }
    mesh.add_or_replace_child(
        head,
        "nose",
        CubeListBuilder::create()
            .tex_offs(54, 0)
            .add_box_with([-1.0, -1.0, -2.0], [2.0, 4.0, 2.0], none),
        PartPose::offset(0.0, -3.0, -4.0),
    );
    mesh.add_or_replace_child(
        root,
        "right_leg",
        CubeListBuilder::create()
            .tex_offs(16, 48)
            .mirror()
            .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], none),
        PartPose::offset(-1.9, 12.0, 0.0),
    );
    mesh.add_or_replace_child(
        root,
        "left_leg",
        CubeListBuilder::create()
            .tex_offs(16, 28)
            .add_box_with([-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], none),
        PartPose::offset(1.9, 12.0, 0.0),
    );
    if pads {
        mesh.add_or_replace_child(
            left_arm,
            "shoulderPad_right",
            CubeListBuilder::create()
                .tex_offs(72, 33)
                .mirror()
                .add_box_with([0.0, 0.0, -3.0], [5.0, 3.0, 6.0], none),
            PartPose::offset_and_rotation(-0.5, -3.5, 0.0, 0.0, 0.0, 0.349_065_85),
        );
        mesh.add_or_replace_child(
            right_arm,
            "shoulderPad_left",
            CubeListBuilder::create()
                .tex_offs(72, 33)
                .add_box_with([-5.0, 0.0, -3.0], [5.0, 3.0, 6.0], none),
            PartPose::offset_and_rotation(0.5, -3.5, 0.0, 0.0, 0.0, -0.349_065_85),
        );
    }
    mesh.add_or_replace_child(
        head,
        "hat",
        CubeListBuilder::create()
            .tex_offs(0, 0)
            .add_box_with([-4.5, -12.0, -4.5], [9.0, 11.0, 9.0], none),
        PartPose::ZERO,
    );
    LayerDefinition::create(mesh, TEXTURE, TEXTURE)
}

/// The guard model, baked in its four forms: index `pads * 2 + quiver`.
pub fn bake() -> [ModelPart; 4] {
    [(false, false), (false, true), (true, false), (true, true)].map(|(p, q)| layer(p, q).bake_root())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(part: &ModelPart) -> Vec<&str> {
        let mut n: Vec<&str> = part.children().map(|(name, _)| name).collect();
        n.sort_unstable();
        n
    }

    fn boxes(part: &ModelPart) -> usize {
        part.polygons.len() / 6 + part.children().map(|(_, c)| boxes(c)).sum::<usize>()
    }

    #[test]
    fn the_parts_are_the_originals() {
        let root = layer(true, true).bake_root();
        assert_eq!(
            names(&root),
            ["body", "head", "left_arm", "left_leg", "right_arm", "right_leg"]
        );
        assert_eq!(names(root.get_child("head").unwrap()), ["hat", "nose"]);
        assert_eq!(names(root.get_child("body").unwrap()), ["quiver"]);
        assert_eq!(names(root.get_child("right_arm").unwrap()), ["shoulderPad_left"]);
        assert_eq!(names(root.get_child("left_arm").unwrap()), ["shoulderPad_right"]);
        assert_eq!(boxes(&root), 11);
        let bare = &bake()[0];
        assert_eq!(names(bare.get_child("body").unwrap()), Vec::<&str>::new());
        assert_eq!(boxes(bare), 8);
    }

    #[test]
    fn the_head_box_lies_on_its_texture_place() {
        let root = layer(false, false).bake_root();
        let head = root.get_child("head").unwrap();
        assert_eq!((head.x, head.y, head.z), (0.0, 1.0, 0.0));
        // The box's net starts at (49, 99): its UVs fall in 49 + 0..32 across and 99 + 0..18 down of 128.
        let (mut u0, mut v0, mut u1, mut v1) = (1.0f32, 1.0f32, 0.0f32, 0.0f32);
        for p in &head.polygons {
            for v in &p.vertices {
                u0 = u0.min(v.u);
                v0 = v0.min(v.v);
                u1 = u1.max(v.u);
                v1 = v1.max(v.v);
            }
        }
        let t = TEXTURE as f32;
        assert_eq!((u0 * t, v0 * t), (49.0, 99.0));
        assert_eq!((u1 * t, v1 * t), (49.0 + 32.0, 99.0 + 18.0));
    }
}
