//! Head variants (the owner's rules, 2026-12-08), two independent choices kept per guard: the face, `plain` or
//! `patch` (one eye under a patch on a strap, in the style of vanilla's weaponsmith; no beards or scars), and the
//! hair, `bald` (as a villager) or `hair` (light brown shaggy hair with a fringe, after the owner's hair reference).
//! Both are drawn in one pass over the villager head, under a helmet, from one texture for each pair; bald and
//! plain draw no pass. Each is chosen once per guard on the server and kept in a tag (`FACE_TAG`, `HAIR_TAG`). The
//! placeholder art is made by this code from the model; no vanilla pixel is in it (`docs/clothing-layout.md`).

#[cfg(test)]
use mod_api::ModelPart;

#[cfg(test)]
use super::art::{Image, Side, faces};
#[cfg(test)]
use super::cloth::tone;
#[cfg(test)]
use super::model::TEXTURE;

/// The tag a guard keeps its face in: `gv:f:<face>`.
pub const FACE_TAG: &str = "gv:f:";
/// The tag a guard keeps its hair in: `gv:h:<hair>`.
pub const HAIR_TAG: &str = "gv:h:";

/// The face variants.
pub const FACES: [&str; 2] = ["plain", "patch"];
/// The hair variants.
pub const HAIRS: [&str; 2] = ["bald", "hair"];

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

/// The head pass's sprite for `hair` and `face`; None for bald and plain, or for a name we have no texture for.
pub fn head_sprite(hair: &str, face: &str) -> Option<String> {
    let known = HAIRS.contains(&hair) && FACES.contains(&face);
    (known && (hair, face) != ("bald", "plain")).then(|| format!("armed_villagers:entity/guard/head_{hair}_{face}"))
}

#[cfg(test)]
const PATCH: [u8; 4] = [30, 24, 22, 255];
#[cfg(test)]
const STRAP: [u8; 4] = [58, 42, 32, 255];
#[cfg(test)]
const HAIR: [u8; 3] = [150, 104, 60];

/// The placeholder head: the patch on the head, the hair on the hat (half a texel over the head, so it stands out).
/// The head's front is 8 x 10 texels; on vanilla's villager face the brow is row 5 and the eyes are row 6 (white and
/// green on columns 1 and 2, green and white on 5 and 6). The patch covers the guard's right eye and the brow over it
/// (columns 1 to 3, rows 5 to 7). As the weaponsmith's, its strap runs from the patch up across the forehead to the
/// left temple (row 1), round the left side on row 1, down across the back, and round the right side on row 6 to the
/// patch. The hair covers the top, a jagged fringe on rows 0 to 2 of the front
/// (above the brow), the sides above the ear line (to row 4 or 5) and the back to row 8 or 9; never the face or the
/// cheeks (the owner, 2026-12-08). Everything else is clear.
#[cfg(test)]
pub fn head_art(tree: &ModelPart, hair: &str, face: &str) -> Image {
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
    if hair == "hair" {
        let hat: Vec<_> = faces(tree, "").into_iter().filter(|f| f.part == "head/hat").collect();
        for f in &hat {
            let [x0, y0, x1, y1] = f.rect;
            for x in x0..x1 {
                // how far down each column of hair reaches, a little ragged
                let ragged = u32::from(tone(HAIR, 1.0, x, y0, 21)[0] > 140);
                let rows = match f.side {
                    Side::Up => y1 - y0,
                    Side::Front => 2 + ragged,
                    Side::Left | Side::Right => 4 + ragged,
                    Side::Back => 8 + ragged,
                    Side::Down => 0,
                };
                for y in y0..y0 + rows {
                    // darker strands down some columns, darker at the tips
                    let strand = if x % 3 == 1 { 0.86 } else { 1.0 };
                    let tip = if y + 1 == y0 + rows && f.side != Side::Up {
                        0.84
                    } else {
                        1.0
                    };
                    img.fill([x, y, x + 1, y + 1], tone(HAIR, strand * tip, x, y, 20));
                }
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
    fn each_guard_keeps_its_variants_and_all_come_up() {
        assert_eq!(pick(7, &FACES), pick(7, &FACES));
        for list in [&FACES, &HAIRS] {
            let seen: std::collections::HashSet<&str> =
                (0..200u128).map(|i| pick(i * 0x9E37_79B9_7F4A_7C15, list)).collect();
            assert_eq!(seen.len(), list.len());
        }
    }

    #[test]
    fn a_guard_keeps_its_variants_in_its_tags() {
        assert_eq!(from_tags(["gv:p:1", "gv:f:patch"], FACE_TAG, &FACES), Some("patch"));
        assert_eq!(from_tags(["gv:f:tattoo"], FACE_TAG, &FACES), None);
        assert_eq!(from_tags(["gv:f:beard", "gv:f:plain"], FACE_TAG, &FACES), Some("plain"));
        assert_eq!(from_tags(["gv:f:patch"], HAIR_TAG, &HAIRS), None);
        assert_eq!(from_tags(["gv:h:hair"], HAIR_TAG, &HAIRS), Some("hair"));
    }

    #[test]
    fn bald_and_plain_and_unknown_heads_draw_no_pass() {
        assert_eq!(head_sprite("bald", "plain"), None);
        assert_eq!(head_sprite("bald", "beard"), None);
        assert_eq!(head_sprite("wig", "patch"), None);
        let sprite = |h, f| head_sprite(h, f).unwrap();
        assert_eq!(sprite("bald", "patch"), "armed_villagers:entity/guard/head_bald_patch");
        assert_eq!(sprite("hair", "plain"), "armed_villagers:entity/guard/head_hair_plain");
    }

    #[test]
    fn a_head_paints_only_the_head_and_the_hair_leaves_the_eyes() {
        let tree = model::bake();
        let head: Vec<_> = faces(&tree, "").into_iter().filter(|f| f.part == "head").collect();
        let hat: Vec<_> = faces(&tree, "").into_iter().filter(|f| f.part == "head/hat").collect();
        let front = head.iter().find(|f| f.side == Side::Front).unwrap().rect;
        for hair in HAIRS {
            for face in FACES {
                let img = head_art(&tree, hair, face);
                let painted = img.px.iter().filter(|p| p[3] != 0).count();
                assert_eq!(painted > 0, (hair, face) != ("bald", "plain"), "{hair} {face}");
                for y in 0..TEXTURE {
                    for x in 0..TEXTURE {
                        let inside = head.iter().chain(&hat).any(|f| {
                            let r = f.rect;
                            (r[0]..r[2]).contains(&x) && (r[1]..r[3]).contains(&y)
                        });
                        assert!(inside || img.get(x, y)[3] == 0, "{hair} {face} {x} {y}");
                    }
                }
                // the hair stays off the face: nothing on the hat's front below the brow
                let hat_front = hat.iter().find(|f| f.side == Side::Front).unwrap().rect;
                for x in hat_front[0]..hat_front[2] {
                    for y in hat_front[1] + 3..hat_front[3] {
                        assert_eq!(img.get(x, y)[3], 0, "{hair} {face} hat front {x} {y}");
                    }
                }
                // the eyes stay: the left eye is always clear, the right one only without a patch
                let y = front[1] + 6;
                for c in [5, 6] {
                    assert_eq!(img.get(front[0] + c, y)[3], 0, "{hair} {face}");
                }
                for c in [1, 2] {
                    assert_eq!(img.get(front[0] + c, y)[3] != 0, face == "patch", "{hair} {face}");
                }
            }
        }
    }
}
