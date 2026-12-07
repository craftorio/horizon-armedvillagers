//! Face variants (the owner's rule, 2026-12-08): a guard has one of a few small faces (a beard, a moustache,
//! stubble, a scar, or none), drawn in a pass over the villager head, so guards of one village do not look all the
//! same. The variant is chosen once per guard on the server and kept in a tag (`TAG`); the placeholder art is made
//! from the model by this code, one 64 x 64 texture a variant with only the head's place painted
//! (`docs/clothing-layout.md`).

#[cfg(test)]
use mod_api::ModelPart;

#[cfg(test)]
use super::art::{Image, Side, faces};
#[cfg(test)]
use super::model::TEXTURE;

/// The tag a guard keeps its face in: `gv:f:<face>`.
pub const TAG: &str = "gv:f:";

/// The face variants; `plain` draws no face pass.
pub const FACES: [&str; 5] = ["plain", "beard", "moustache", "stubble", "scar"];

/// The face kept in a guard's tags, if it has a known one.
pub fn from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<&'static str> {
    let name = tags.into_iter().find_map(|t| t.strip_prefix(TAG))?;
    FACES.iter().copied().find(|f| *f == name)
}

/// The variant of a guard with seed `uuid`.
pub fn face_of(uuid: u128) -> &'static str {
    let h = (uuid as u64) ^ ((uuid >> 64) as u64);
    let h = (h ^ (h >> 33)).wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    FACES[((h >> 40) % FACES.len() as u64) as usize]
}

/// The face pass's sprite of variant `face`; None for `plain` or a name we have no texture for.
pub fn face_sprite(face: &str) -> Option<String> {
    (face != "plain" && FACES.contains(&face)).then(|| format!("armed_villagers:entity/guard/face_{face}"))
}

#[cfg(test)]
const HAIR: [u8; 4] = [74, 50, 32, 255];
#[cfg(test)]
const DARK: [u8; 4] = [60, 48, 40, 255];
#[cfg(test)]
const SCAR: [u8; 4] = [196, 120, 116, 255];

#[cfg(test)]
/// The placeholder face `face` on the head's front and sides (the head is 10 texels high: its eyes on rows 4 and
/// 5, the nose over the middle of rows 7 to 9). Everything else is clear.
pub fn face_art(tree: &ModelPart, face: &str) -> Image {
    let mut img = Image::clear(TEXTURE);
    for f in faces(tree, "").into_iter().filter(|f| f.part == "head") {
        let [x0, y0, x1, _] = f.rect;
        let front = f.side == Side::Front;
        let sides = matches!(f.side, Side::Left | Side::Right);
        match face {
            "beard" if front || sides => {
                img.fill([x0, y0 + 7, x1, y0 + 10], HAIR);
                if front {
                    img.fill([x0 + 1, y0 + 6, x1 - 1, y0 + 7], HAIR);
                }
            }
            "moustache" if front => {
                img.fill([x0 + 1, y0 + 7, x0 + 3, y0 + 8], HAIR);
                img.fill([x1 - 3, y0 + 7, x1 - 1, y0 + 8], HAIR);
                img.fill([x0 + 1, y0 + 8, x0 + 2, y0 + 9], HAIR);
                img.fill([x1 - 2, y0 + 8, x1 - 1, y0 + 9], HAIR);
            }
            "stubble" if front || sides => {
                for y in y0 + 7..y0 + 10 {
                    for x in x0..x1 {
                        if (x + y) % 2 == 0 {
                            img.fill([x, y, x + 1, y + 1], DARK);
                        }
                    }
                }
            }
            "scar" if front => {
                for i in 0..3 {
                    img.fill([x0 + 1 + i, y0 + 3 + i, x0 + 2 + i, y0 + 4 + i], SCAR);
                }
            }
            _ => {}
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::model;

    #[test]
    fn each_guard_keeps_its_face_and_all_faces_come_up() {
        assert_eq!(face_of(7), face_of(7));
        let seen: std::collections::HashSet<&str> = (0..200u128).map(|i| face_of(i * 0x9E37_79B9_7F4A_7C15)).collect();
        assert_eq!(seen.len(), FACES.len());
    }

    #[test]
    fn a_guard_keeps_the_face_in_its_tag() {
        assert_eq!(from_tags(["gv:p:1", "gv:f:scar"]), Some("scar"));
        assert_eq!(from_tags(["gv:f:tattoo"]), None);
        assert_eq!(from_tags(["gv:a:3"]), None);
    }

    #[test]
    fn plain_and_unknown_faces_draw_no_pass() {
        assert_eq!(face_sprite("plain"), None);
        assert_eq!(face_sprite("tattoo"), None);
        assert_eq!(
            face_sprite("beard").as_deref(),
            Some("armed_villagers:entity/guard/face_beard")
        );
    }

    #[test]
    fn a_face_paints_only_the_head() {
        let tree = model::bake();
        let head: Vec<[u32; 4]> = faces(&tree, "")
            .into_iter()
            .filter(|f| f.part == "head")
            .map(|f| f.rect)
            .collect();
        for face in &FACES[1..] {
            let img = face_art(&tree, face);
            let mut painted = 0;
            for y in 0..TEXTURE {
                for x in 0..TEXTURE {
                    if img.get(x, y)[3] != 0 {
                        painted += 1;
                        assert!(
                            head.iter()
                                .any(|r| (r[0]..r[2]).contains(&x) && (r[1]..r[3]).contains(&y)),
                            "{face} {x} {y}"
                        );
                    }
                }
            }
            assert!(painted > 0, "{face}");
        }
        assert!(face_art(&tree, "plain").px.iter().all(|p| p[3] == 0));
    }
}
