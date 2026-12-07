//! The template and the placeholder clothing follow the model (design D7).
use super::*;
use crate::look::model;

/// Whether two rectangles share a texel.
fn overlap(a: [u32; 4], b: [u32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Parts that read the same texels on purpose: the two pads, the mirrored arms and legs, and the quiver on the
/// hat's place (the hat never shows in the clothing pass).
fn shared(a: &str, b: &str) -> bool {
    let pair = |x: &str, y: &str| (a == x && b == y) || (a == y && b == x);
    pair("left_arm/shoulderPad_right", "right_arm/shoulderPad_left")
        || pair("right_arm", "left_arm")
        || pair("right_leg", "left_leg")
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
fn the_clothing_leaves_the_head_and_the_hands_clear_and_differs_by_colour() {
    let tree = model::bake();
    let blue = clothing(&tree, UNIFORMS[0].1);
    let red = clothing(&tree, UNIFORMS[1].1);
    assert_ne!(blue, red);
    let clear = |img: &Image, r: [u32; 4]| (r[1]..r[3]).all(|y| (r[0]..r[2]).all(|x| img.get(x, y)[3] == 0));
    assert!(clear(&blue, [0, 0, 32, 18]), "the head");
    assert!(clear(&blue, [44, 38, 60, 46]), "the hands");
    assert!(clear(&blue, [16, 20, 44, 38]), "the body under the robe");
    // every face of the robe, the pads and the quiver is painted
    for f in faces(&tree, "") {
        let painted = f.part == "body/jacket" || f.part == "body/quiver" || f.part.contains("shoulderPad");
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

/// `make clothing-art`: the template for the artist and the placeholder clothing in each uniform colour.
#[test]
#[ignore = "writes the art files"]
fn clothing_art() {
    let tree = model::bake();
    let root = env!("CARGO_MANIFEST_DIR");
    std::fs::create_dir_all(format!("{root}/docs/art")).unwrap();
    write(&format!("{root}/docs/art/clothing-template.png"), &template(&tree));
    for face in &crate::look::face::FACES[1..] {
        let path = format!("{root}/assets/armed_villagers/textures/entity/guard/face_{face}.png");
        write(&path, &crate::look::face::face_art(&tree, face));
    }
    for (name, colour) in UNIFORMS {
        let path = format!("{root}/assets/armed_villagers/textures/entity/guard/clothing_{name}.png");
        write(&path, &clothing(&tree, colour));
    }
}
