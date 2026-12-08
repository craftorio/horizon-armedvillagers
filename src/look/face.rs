//! Head variants (the owner's rules, 2026-12-08): every guard is bald, and its face is `plain` or `patch` (one eye
//! under a patch on a strap, in the style of vanilla's weaponsmith; no beards or scars). The patch is drawn in one
//! pass over the villager head, under a helmet; a plain face draws no pass. The face is chosen once per guard on the
//! server and kept in a tag (`FACE_TAG`). The hair variant is gone (the owner, 2026-12-08: it stood out through a
//! helmet and looked unnatural); an older guard's hair tag `gv:h:` is passed over, and it keeps its face. The art is
//! made by this code from the model; no vanilla pixel is in it (`docs/clothing-layout.md`).

#[cfg(test)]
use mod_api::ModelPart;

#[cfg(test)]
use super::art::{Image, Side, faces};
#[cfg(test)]
use super::model::TEXTURE;

/// The tag a guard keeps its face in: `gv:f:<face>`.
pub const FACE_TAG: &str = "gv:f:";

/// The face variants.
pub const FACES: [&str; 2] = ["plain", "patch"];

/// The variant of `list` kept in a guard's tags under `tag`, if it has a known one. A tag of a variant that is gone
/// (an older version's beard) is passed over, so a new one is chosen once.
pub fn from_tags<'a>(
    tags: impl IntoIterator<Item = &'a str>,
    tag: &str,
    list: &[&'static str],
) -> Option<&'static str> {
    tags.into_iter()
        .filter_map(|t| t.strip_prefix(tag))
        .find_map(|name| list.iter().copied().find(|f| *f == name))
}

/// One of `list` for a guard with seed `seed`.
pub fn pick(seed: u128, list: &[&'static str]) -> &'static str {
    let h = (seed as u64) ^ ((seed >> 64) as u64);
    let h = (h ^ (h >> 33)).wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    list[((h >> 40) % list.len() as u64) as usize]
}

/// The head pass's sprite for `face`; None for a plain face, or for a name we have no texture for.
pub fn head_sprite(face: &str) -> Option<String> {
    (face == "patch").then(|| "armed_villagers:entity/guard/head_bald_patch".to_owned())
}

#[cfg(test)]
const PATCH: [u8; 4] = [30, 24, 22, 255];
#[cfg(test)]
const STRAP: [u8; 4] = [58, 42, 32, 255];

/// The head with an eye patch. The head's front is 8 x 10 texels; on vanilla's villager face the brow is row 5 and
/// the eyes are row 6 (white and green on columns 1 and 2, green and white on 5 and 6). The patch covers the guard's
/// right eye and the brow over it (columns 1 to 3, rows 5 to 7). As the weaponsmith's, its strap runs from the patch
/// up across the forehead to the left temple (row 1), round the left side on row 1, down across the back, and round
/// the right side on row 6 to the patch. Everything else is clear.
#[cfg(test)]
pub fn head_art(tree: &ModelPart, face: &str) -> Image {
    let mut img = Image::clear(TEXTURE);
    let head: Vec<_> = faces(tree, "").into_iter().filter(|f| f.part == "head").collect();
    if face == "patch" {
        for f in &head {
            let [x0, y0, x1, _] = f.rect;
            let dot = |img: &mut Image, c: u32, r: u32| img.fill([x0 + c, y0 + r, x0 + c + 1, y0 + r + 1], STRAP);
            match f.side {
                Side::Front => {
                    dot(&mut img, 0, 6);
                    for c in 4..8 {
                        dot(&mut img, c, 8 - c);
                    }
                    img.fill([x0 + 1, y0 + 5, x0 + 4, y0 + 8], PATCH);
                }
                Side::Right => img.fill([x0, y0 + 6, x1, y0 + 7], STRAP),
                Side::Left => img.fill([x0, y0 + 1, x1, y0 + 2], STRAP),
                Side::Back => {
                    for c in 0..x1 - x0 {
                        dot(&mut img, c, 1 + c * 5 / 7);
                    }
                }
                _ => {}
            }
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::model;

    #[test]
    fn each_guard_keeps_its_face_and_both_come_up() {
        assert_eq!(pick(7, &FACES), pick(7, &FACES));
        let seen: std::collections::HashSet<&str> =
            (0..200u128).map(|i| pick(i * 0x9E37_79B9_7F4A_7C15, &FACES)).collect();
        assert_eq!(seen.len(), FACES.len());
    }

    #[test]
    fn a_guard_keeps_its_face_in_its_tags_and_an_old_hair_tag_is_passed_over() {
        assert_eq!(from_tags(["gv:p:1", "gv:f:patch"], FACE_TAG, &FACES), Some("patch"));
        assert_eq!(from_tags(["gv:f:tattoo"], FACE_TAG, &FACES), None);
        assert_eq!(from_tags(["gv:f:beard", "gv:f:plain"], FACE_TAG, &FACES), Some("plain"));
        // a guard that had hair keeps its face
        assert_eq!(from_tags(["gv:h:hair", "gv:f:patch"], FACE_TAG, &FACES), Some("patch"));
    }

    #[test]
    fn only_the_patch_draws_a_pass_and_every_head_is_bald() {
        assert_eq!(head_sprite("plain"), None);
        assert_eq!(head_sprite("beard"), None);
        assert_eq!(
            head_sprite("patch").unwrap(),
            "armed_villagers:entity/guard/head_bald_patch"
        );
        let root = env!("CARGO_MANIFEST_DIR");
        let guard = format!("{root}/assets/armed_villagers/textures/entity/guard");
        assert!(std::path::Path::new(&format!("{guard}/head_bald_patch.png")).exists());
        for gone in ["head_hair_plain.png", "head_hair_patch.png"] {
            assert!(!std::path::Path::new(&format!("{guard}/{gone}")).exists(), "{gone}");
        }
    }

    #[test]
    fn a_head_paints_only_the_head_and_leaves_the_eyes() {
        let tree = model::bake();
        let head: Vec<_> = faces(&tree, "").into_iter().filter(|f| f.part == "head").collect();
        let front = head.iter().find(|f| f.side == Side::Front).unwrap().rect;
        for face in FACES {
            let img = head_art(&tree, face);
            let painted = img.px.iter().filter(|p| p[3] != 0).count();
            assert_eq!(painted > 0, face == "patch", "{face}");
            for y in 0..TEXTURE {
                for x in 0..TEXTURE {
                    let inside = head.iter().any(|f| {
                        let r = f.rect;
                        (r[0]..r[2]).contains(&x) && (r[1]..r[3]).contains(&y)
                    });
                    assert!(inside || img.get(x, y)[3] == 0, "{face} {x} {y}");
                }
            }
            // the eyes stay: the left eye is always clear, the right one only without a patch
            let y = front[1] + 6;
            for c in [5, 6] {
                assert_eq!(img.get(front[0] + c, y)[3], 0, "{face}");
            }
            for c in [1, 2] {
                assert_eq!(img.get(front[0] + c, y)[3] != 0, face == "patch", "{face}");
            }
        }
    }
}
