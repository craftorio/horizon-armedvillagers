//! The armour's place on the guard: each layer lies outside the one under it, so no two surfaces are at one depth.
use mod_api::{CubeDeformation, CubeListBuilder, LayerDefinition, MeshDefinition, PartId, PartPose};

use super::super::model;
use super::super::pose::{Frame, REST, pose};
use super::*;

/// The least gap between two layers, in texels: the chestplate clears the coat by 0.16.
const GAP: f32 = 0.15;

/// A top part `name` at `at` with one box grown by `grow`.
fn part(mesh: &mut MeshDefinition, name: &str, at: [f32; 3], origin: [f32; 3], size: [f32; 3], grow: f32) -> PartId {
    let root = mesh.root();
    let b = CubeListBuilder::create().add_box_with(origin, size, CubeDeformation::new(grow));
    mesh.add_or_replace_child(root, name, b, PartPose::offset(at[0], at[1], at[2]))
}

/// Vanilla's zombie villager armour layers, with the numbers of the game's model data
/// (`minecraft:zombie_villager#helmet` and the others in `entity-models.json`).
fn vanilla() -> [ModelPart; 4] {
    let mut helmet = MeshDefinition::new();
    let head = part(&mut helmet, "head", [0.0; 3], [-4.0, -10.0, -4.0], [8.0; 3], 1.0);
    let hat = CubeListBuilder::create().add_box_with([-4.0, -8.0, -4.0], [8.0; 3], CubeDeformation::new(1.5));
    helmet.add_or_replace_child(head, "hat", hat, PartPose::ZERO);
    let mut chest = MeshDefinition::new();
    part(&mut chest, "body", [0.0; 3], [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], 1.1);
    part(
        &mut chest,
        "right_arm",
        [-5.0, 2.0, 0.0],
        [-3.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        1.0,
    );
    part(
        &mut chest,
        "left_arm",
        [5.0, 2.0, 0.0],
        [-1.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        1.0,
    );
    let legs = |grow: f32, body: bool| {
        let mut m = MeshDefinition::new();
        if body {
            part(&mut m, "body", [0.0; 3], [-4.0, 0.0, -2.0], [8.0, 12.0, 4.0], grow);
        }
        for (name, x) in [("right_leg", -2.0), ("left_leg", 2.0)] {
            part(&mut m, name, [x, 12.0, 0.0], [-2.0, 0.0, -2.0], [4.0, 12.0, 4.0], grow);
        }
        LayerDefinition::create(m, 64, 32).bake_root()
    };
    let bake = |m: MeshDefinition| LayerDefinition::create(m, 64, 32).bake_root();
    [bake(helmet), bake(chest), legs(0.6, true), legs(1.1, false)]
}

/// The box `[min, max]` of the part at `path` in `tree` posed as `poses`, in the model's texels: the top part's
/// pose (its place and scale; the rest pose has no turn), the parts below at their own place.
fn bounds(tree: &ModelPart, poses: &Poses, path: &str) -> [[f32; 3]; 2] {
    let mut names = path.split('/');
    let top = names.next().unwrap();
    let p = top_pose(poses, top);
    let mut part = tree.get_child(top).unwrap();
    let mut at = [p.x, p.y, p.z];
    let scale = [p.x_scale, p.y_scale, p.z_scale];
    for name in names {
        part = part.get_child(name).unwrap();
        at = [at[0] + part.x, at[1] + part.y, at[2] + part.z];
    }
    let mut b = [[f32::MAX; 3], [f32::MIN; 3]];
    for v in part.polygons.iter().flat_map(|p| &p.vertices) {
        for i in 0..3 {
            let w = at[i] + v.pos[i] * scale[i];
            b[0][i] = b[0][i].min(w);
            b[1][i] = b[1][i].max(w);
        }
    }
    b
}

fn top_pose(p: &Poses, name: &str) -> PartPose {
    match name {
        "head" => p.head,
        "body" => p.body,
        "right_arm" => p.right_arm,
        "left_arm" => p.left_arm,
        "right_leg" => p.right_leg,
        _ => p.left_leg,
    }
}

/// How far the box reaches out from the part's middle on `side`: 0 top (-y), 1 front (-z), 2 right (-x).
fn reach(b: [[f32; 3]; 2], pivot: [f32; 3], side: usize) -> f32 {
    let axis = [1, 2, 0][side];
    pivot[axis] - b[0][axis]
}

/// The layers at `path`s, inside out, each one at least [`GAP`] outside the one before it on each side.
fn assert_layers(layers: &[(&str, [[f32; 3]; 2])], pivot: [f32; 3], sides: &[usize]) {
    for pair in layers.windows(2) {
        let ((inner, a), (outer, b)) = (pair[0], pair[1]);
        for &side in sides {
            let (r0, r1) = (reach(a, pivot, side), reach(b, pivot, side));
            assert!(
                r1 - r0 >= GAP,
                "{outer} lies {:.2} out of {inner} on side {side}",
                r1 - r0
            );
        }
    }
}

#[test]
fn the_four_slots_use_vanillas_zombie_villager_layers() {
    assert_eq!(LAYERS.len(), 4);
    for (name, part) in LAYERS.iter().zip(["helmet", "chestplate", "leggings", "boots"]) {
        assert_eq!(*name, format!("minecraft:zombie_villager#{part}"));
    }
}

#[test]
fn only_the_chestplate_body_is_drawn_deeper() {
    let p = pose(&Frame::default());
    for slot in [0, 2, 3] {
        assert_eq!(slot_poses(slot, &p), p);
    }
    let chest = slot_poses(1, &p);
    assert_eq!(chest.body.z_scale, CHEST_DEPTH);
    assert_eq!(chest.body.x_scale, 1.0);
    assert_eq!((chest.head, chest.right_arm), (p.head, p.right_arm));
}

/// Without the fit, vanilla's helmet on our head pivot has its top on the head's top and under the hat.
#[test]
fn an_unfitted_helmet_sits_one_texel_low() {
    let [helmet, ..] = vanilla();
    let body = model::bake();
    let top = |tree: &ModelPart, path: &str| bounds(tree, &REST, path)[0][1];
    assert_eq!(top(&helmet, "head"), top(&body, "head"), "the same depth: z-fighting");
    assert!(
        top(&helmet, "head") > top(&body, "head/hat"),
        "the hat through the helmet"
    );
}

/// The head, the hat (the type layer), the helmet: inside out, on the top, the front and the sides, as on vanilla's
/// zombie villager (1 texel from the head, 0.49 from the hat).
#[test]
fn the_fitted_helmet_lies_over_the_hat_where_vanilla_has_it() {
    let [mut helmet, ..] = vanilla();
    fit_helmet(&mut helmet);
    let body = model::bake();
    let b = |tree: &ModelPart, path: &str| bounds(tree, &slot_poses(0, &REST), path);
    let pivot = [0.0, -5.0, 0.0];
    let layers = [
        ("head", bounds(&body, &REST, "head")),
        ("hat", bounds(&body, &REST, "head/hat")),
        ("helmet", b(&helmet, "head")),
    ];
    assert_layers(&layers, pivot, &[0, 1, 2]);
    let (head, helm) = (layers[0].1, layers[2].1);
    assert!(
        (head[0][1] - helm[0][1] - HEAD_PIVOT).abs() < 1e-4,
        "one texel over the head's top"
    );
    // the helmet's own hat moved with it, to vanilla's -9.5
    let hat = b(&helmet, "head/hat");
    assert!((hat[0][1] - (-9.5)).abs() < 1e-4, "{hat:?}");
    // the bottom rim stays one texel above the chin, as vanilla's
    assert!((helm[1][1] - (head[1][1] - 1.0)).abs() < 1e-4);
}

/// The body, the coat, the chestplate's body (drawn deeper); the leggings' body is under the body's front.
#[test]
fn the_chestplate_lies_over_the_coat() {
    let [_, chest, leggings, _] = vanilla();
    let body = model::bake();
    let b = |tree: &ModelPart, path: &str, slot: usize| bounds(tree, &slot_poses(slot, &REST), path);
    let pivot = [0.0, 6.0, 0.0];
    let layers = [
        ("body", bounds(&body, &REST, "body")),
        ("coat", bounds(&body, &REST, "body/coat")),
        ("chestplate", b(&chest, "body", 1)),
    ];
    assert_layers(&layers, pivot, &[1, 2]);
    assert!(reach(b(&leggings, "body", 2), pivot, 1) + GAP <= reach(layers[0].1, pivot, 1));
}

/// The arm and hand, the sleeve, the chestplate's arm.
#[test]
fn the_chestplate_arms_lie_over_the_sleeves() {
    let [_, chest, ..] = vanilla();
    let body = model::bake();
    let b = |tree: &ModelPart, path: &str| bounds(tree, &slot_poses(1, &REST), path);
    for arm in ["right_arm", "left_arm"] {
        let pivot = [
            top_pose(&REST, arm).x + if arm == "right_arm" { -1.0 } else { 1.0 },
            4.0,
            0.0,
        ];
        let layers = [
            ("arm", bounds(&body, &REST, arm)),
            ("sleeve", bounds(&body, &REST, &format!("{arm}/sleeve"))),
            ("chestplate", b(&chest, arm)),
        ];
        assert_layers(&layers, pivot, &[0, 1, 2]);
    }
}

/// The leg, the pants, the leggings, the boots.
#[test]
fn the_leggings_and_boots_lie_over_the_pants() {
    let [_, _, leggings, boots] = vanilla();
    let body = model::bake();
    for leg in ["right_leg", "left_leg"] {
        let pivot = [top_pose(&REST, leg).x, 18.0, 0.0];
        let b = |tree: &ModelPart, path: &str, slot: usize| bounds(tree, &slot_poses(slot, &REST), path);
        let layers = [
            ("leg", bounds(&body, &REST, leg)),
            ("pants", bounds(&body, &REST, &format!("{leg}/pants"))),
            ("leggings", b(&leggings, leg, 2)),
            ("boots", b(&boots, leg, 3)),
        ];
        assert_layers(&layers, pivot, &[1, 2]);
    }
}

/// A game with no head in the helmet layer leaves the tree as it is.
#[test]
fn fitting_a_tree_without_a_head_does_nothing() {
    let [_, chest, ..] = vanilla();
    let mut copy = chest.clone();
    fit_helmet(&mut copy);
    assert_eq!(copy, chest);
}
