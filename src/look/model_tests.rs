//! The guard model's parts and where each box reads the 64 x 64 texture (design D5).
use super::*;

fn names(part: &ModelPart) -> Vec<&str> {
    let mut n: Vec<&str> = part.children().map(|(name, _)| name).collect();
    n.sort_unstable();
    n
}

fn part<'a>(root: &'a ModelPart, path: &str) -> &'a ModelPart {
    path.split('/').fold(root, |p, name| p.get_child(name).unwrap())
}

/// The texels box `n` of `part` reads: min u, min v, max u, max v.
fn net(part: &ModelPart, n: usize) -> [f32; 4] {
    let t = TEXTURE as f32;
    let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in &part.polygons[n * 6..n * 6 + 6] {
        for v in &p.vertices {
            r = [
                r[0].min(v.u * t),
                r[1].min(v.v * t),
                r[2].max(v.u * t),
                r[3].max(v.v * t),
            ];
        }
    }
    r
}

#[test]
fn the_parts_and_their_parents() {
    let root = bake();
    assert_eq!(
        names(&root),
        ["body", "head", "left_arm", "left_leg", "right_arm", "right_leg"]
    );
    assert_eq!(names(part(&root, "head")), ["hat", "nose"]);
    assert_eq!(names(part(&root, "body")), ["coat", "quiver"], "no robe");
    assert_eq!(names(part(&root, "right_arm")), ["sleeve"], "no pad boxes");
    assert_eq!(names(part(&root, "left_arm")), ["sleeve"], "no pad boxes");
    assert_eq!(names(part(&root, "right_leg")), ["pants"]);
    for path in OUTER.iter().chain([&QUIVER, &HAT]) {
        assert!(root.part_index(path).is_some(), "{path}");
    }
}

/// Each box lies on the villager's place of the texture (the table of design D5).
#[test]
fn each_box_reads_its_place_on_the_villager_texture() {
    let root = bake();
    for (path, n, want) in [
        ("head", 0, [0.0, 0.0, 32.0, 18.0]),
        ("head/nose", 0, [24.0, 0.0, 32.0, 6.0]),
        ("head/hat", 0, [32.0, 0.0, 64.0, 18.0]),
        ("body", 0, [16.0, 20.0, 44.0, 38.0]),
        ("right_arm", 0, [44.0, 22.0, 60.0, 34.0]),
        ("right_arm", 1, [44.0, 38.0, 60.0, 46.0]),
        ("left_arm", 1, [44.0, 38.0, 60.0, 46.0]),
        ("right_leg", 0, [0.0, 22.0, 16.0, 38.0]),
        ("left_leg", 0, [0.0, 22.0, 16.0, 38.0]),
        ("body/quiver", 0, [32.0, 0.0, 52.0, 15.0]),
        ("body/coat", 0, [0.0, 38.0, 28.0, 56.0]),
        ("right_arm/sleeve", 0, [44.0, 46.0, 60.0, 58.0]),
        ("left_leg/pants", 0, [28.0, 46.0, 44.0, 62.0]),
    ] {
        assert_eq!(net(part(&root, path), n), want, "{path} box {n}");
    }
}

#[test]
fn the_left_arm_and_leg_are_mirrored() {
    let root = bake();
    for (right, left) in [("right_arm", "left_arm"), ("right_leg", "left_leg")] {
        let (r, l) = (part(&root, right), part(&root, left));
        assert_eq!(net(r, 0), net(l, 0));
        // a mirrored box keeps its net and swaps its sides: its west face looks east
        let west_x = |p: &ModelPart| p.polygons[2].normal[0];
        assert_eq!((west_x(r), west_x(l)), (-1.0, 1.0), "{left} is mirrored");
    }
}

/// The outer layer lies over each part, as a player skin's second layer.
#[test]
fn the_outer_layer_lies_over_its_part() {
    let root = bake();
    let depth = |p: &ModelPart| {
        let zs = p.polygons.iter().flat_map(|f| f.vertices.iter().map(|v| v.pos[2]));
        zs.fold(f32::MIN, f32::max)
    };
    for (inner, outer, grow) in [
        ("body", "body/coat", 0.25),
        ("right_arm", "right_arm/sleeve", 0.5),
        ("left_leg", "left_leg/pants", 0.25),
    ] {
        let gap = depth(part(&root, outer)) - depth(part(&root, inner));
        assert!((gap - grow).abs() < 1e-5, "{outer} {gap}");
    }
}
