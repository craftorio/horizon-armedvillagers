//! The template and the placeholder clothing follow the model (design D7).
use super::*;
use crate::look::cloth::COATS;
use crate::look::cloth::clothing;
use crate::look::model;
use crate::look::passes::TYPES;

/// Whether two rectangles share a texel.
fn overlap(a: [u32; 4], b: [u32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Parts that read the same texels on purpose: the mirrored arms and legs, and the quiver on the hat's place (the hat
/// never shows in the clothing pass).
fn shared(a: &str, b: &str) -> bool {
    let pair = |x: &str, y: &str| (a == x && b == y) || (a == y && b == x);
    pair("right_arm", "left_arm")
        || pair("right_leg", "left_leg")
        || pair("right_arm/sleeve", "left_arm/sleeve")
        || pair("right_leg/pants", "left_leg/pants")
        || pair("head/hat", "body/quiver")
}

#[test]
fn the_top_of_the_head_looks_up() {
    let tree = model::bake();
    let head = faces(&tree, "")
        .into_iter()
        .filter(|f| f.part == "head")
        .collect::<Vec<_>>();
    // the head's net: top 8..16 and bottom 16..24 on rows 0..8, the sides on rows 8..18
    let up = head.iter().find(|f| f.side == Side::Up).unwrap();
    assert_eq!(up.rect, [8, 0, 16, 8]);
    let front = head.iter().find(|f| f.side == Side::Front).unwrap();
    assert_eq!(front.rect, [8, 8, 16, 18]);
}

#[test]
fn no_two_parts_read_the_same_texels_unless_they_share_on_purpose() {
    let all = faces(&model::bake(), "");
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            if a.part != b.part && overlap(a.rect, b.rect) {
                assert!(
                    shared(&a.part, &b.part),
                    "{} {:?} and {} {:?}",
                    a.part,
                    a.rect,
                    b.part,
                    b.rect
                );
            }
        }
    }
}

#[test]
fn the_template_paints_each_face_in_its_parts_colour_and_nothing_else() {
    let tree = model::bake();
    let img = template(&tree);
    let all = faces(&tree, "");
    for f in &all {
        let drawn_over = all.iter().any(|o| o.part != f.part && overlap(o.rect, f.rect));
        if drawn_over || f.rect[0] == f.rect[2] || f.rect[1] == f.rect[3] {
            continue;
        }
        let want = shade(part_colour(&f.part), side_shade(f.side));
        let (x, y) = ((f.rect[0] + f.rect[2]) / 2, (f.rect[1] + f.rect[3]) / 2);
        assert_eq!(img.get(x, y), want, "{} {:?}", f.part, f.side);
    }
    for y in 0..TEXTURE {
        for x in 0..TEXTURE {
            let inside = all.iter().any(|f| overlap(f.rect, [x, y, x + 1, y + 1]));
            assert_eq!(img.get(x, y)[3] == 255, inside, "texel {x} {y}");
        }
    }
}

#[test]
fn the_clothing_leaves_the_head_clear_and_differs_by_type() {
    let tree = model::bake();
    let blue = clothing(&tree, COATS[0].1);
    let red = clothing(&tree, COATS[1].1);
    assert_ne!(blue, red);
    let clear = |img: &Image, r: [u32; 4]| (r[1]..r[3]).all(|y| (r[0]..r[2]).all(|x| img.get(x, y)[3] == 0));
    assert!(clear(&blue, [0, 0, 32, 18]), "the head");
    assert!(clear(&blue, [44, 38, 48, 42]), "the hand's top, inside the sleeve");
    assert!(clear(&blue, [0, 56, 28, 64]), "below the jacket's place");
    // the outer layer shows the inner one through: the jacket's V neck and the pants' knees are clear
    let jacket_front = [6, 44, 14, 56];
    assert!(blue.get(jacket_front[0] + 4, jacket_front[1])[3] == 0, "the V neck");
    let pants_front = [32, 50, 36, 62];
    assert!(
        blue.get(pants_front[0] + 1, pants_front[1] + 7)[3] == 0,
        "the trousers show under the pants"
    );
    assert!(blue.get(pants_front[0] + 1, pants_front[1] + 2)[3] == 255, "the skirt");
    // every face of the body, the legs and the quiver is painted
    for f in faces(&tree, "") {
        let painted = ["body", "body/quiver", "right_leg", "left_leg"].contains(&f.part.as_str());
        if painted && f.rect[0] < f.rect[2] && f.rect[1] < f.rect[3] {
            assert_eq!(blue.get(f.rect[0], f.rect[1])[3], 255, "{} {:?}", f.part, f.side);
        }
    }
}

fn write(path: &str, img: &Image) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.size, img.size);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&img.bytes()).unwrap();
}

/// `make clothing-art`: the template for the artist and the placeholder clothing of each villager type.
#[test]
#[ignore = "writes the art files"]
fn clothing_art() {
    let tree = model::bake();
    let root = env!("CARGO_MANIFEST_DIR");
    std::fs::create_dir_all(format!("{root}/docs/art")).unwrap();
    write(&format!("{root}/docs/art/clothing-template.png"), &template(&tree));
    use crate::look::face::{FACES, HAIRS, head_art};
    for hair in HAIRS {
        for face in FACES.iter().filter(|f| (hair, **f) != ("bald", "plain")) {
            let path = format!("{root}/assets/armed_villagers/textures/entity/guard/head_{hair}_{face}.png");
            write(&path, &head_art(&tree, hair, face));
        }
    }
    for (name, colour) in COATS {
        let path = format!("{root}/assets/armed_villagers/textures/entity/guard/clothing_{name}.png");
        write(&path, &clothing(&tree, colour));
    }
}

/// Each villager type has a coat, a little apart from the others, and its texture is in the assets.
#[test]
fn each_villager_type_has_its_coat() {
    let names: Vec<&str> = COATS.iter().map(|(n, _)| *n).collect();
    let mut types = TYPES.to_vec();
    types.sort_unstable();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, types);
    for (name, c) in COATS {
        // a tint of the reference's brown: red over green over blue
        assert!(c[0] > c[1] && c[1] > c[2], "{name}");
        let root = env!("CARGO_MANIFEST_DIR");
        let path = format!("{root}/assets/armed_villagers/textures/entity/guard/clothing_{name}.png");
        assert!(std::path::Path::new(&path).exists(), "{path}");
    }
}
