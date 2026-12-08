//! The placeholder clothing, drawn texel by texel as a hand-drawn Minecraft texture (the owner, 2026-12-08): each
//! material in five tones with a fixed per-texel noise, darker edges and folds, a lighter chest. It follows the
//! owner's guard coat reference (`horizon-work/art-refs/armed-villagers/guard-coat-reference.png`, made by the
//! owner): a brown coat to the knees with a laced V neck, a belt with a square iron buckle, an open front with tan
//! trim, dark sleeves with a wide tan band, skin-coloured hands, grey iron shoulder pads with rivets, dark trousers, boots with a folded cuff.
//! The model has no robe: the coat's skirt is painted on the upper legs, so it splits with the legs as they walk.
//! As a player skin, the clothing has two layers: the inner one on the body, arms and legs (the coat, the sleeves,
//! the trousers, the boots) and an outer one a quarter texel over it (`model::OUTER`: the belt and buckle, the
//! pads and the sleeve bands, the skirt with its trim, the boot cuffs), so those stand out.
//! Each villager type colours the coat cloth (`COATS`, a placeholder; the art in use is sampled from the reference). No pixel of
//! vanilla or of the original mod is in it.

use mod_api::ModelPart;

use super::art::{Face, Image, Side, faces};
use super::model::TEXTURE;

/// The coat cloth of each villager type: the reference's brown, shifted a little.
pub const COATS: [(&str, [u8; 3]); 7] = [
    ("plains", [112, 66, 42]),
    ("desert", [132, 90, 54]),
    ("jungle", [100, 72, 38]),
    ("savanna", [124, 60, 38]),
    ("snow", [120, 96, 82]),
    ("swamp", [90, 70, 44]),
    ("taiga", [86, 54, 36]),
];

const LEATHER: [u8; 3] = [104, 68, 40];
const DARK_LEATHER: [u8; 3] = [70, 44, 26];
const TAN: [u8; 3] = [206, 168, 116];
const SKIN: [u8; 3] = [190, 128, 94];
const SLEEVE: [u8; 3] = [62, 54, 52];
const TROUSERS: [u8; 3] = [54, 48, 46];
const BOOT_CUFF: [u8; 3] = [152, 100, 62];
const BOOT: [u8; 3] = [96, 60, 36];
const IRON: [u8; 3] = [156, 156, 162];
/// The shoulder pads: grey iron, as on the owner's references (the owner, 2026-12-08; copper before). Change these
/// four to recolour every pad.
const PAD: [u8; 3] = [140, 138, 140];
const PAD_LIGHT: [u8; 3] = [178, 176, 178];
const PAD_DARK: [u8; 3] = [94, 92, 96];
const RIVET: [u8; 4] = [206, 206, 210, 255];

/// A fixed noise from 0 to 1 for texel `x`, `y` and material `salt`.
fn noise(x: u32, y: u32, salt: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ salt.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xFFFF) as f32 / 65_535.0
}

/// One of five tones of `c` at texel `x`, `y`, around brightness `k`.
pub(super) fn tone(c: [u8; 3], k: f32, x: u32, y: u32, salt: u32) -> [u8; 4] {
    const TONES: [f32; 5] = [0.82, 0.9, 0.97, 1.0, 1.07];
    let f = k * TONES[(noise(x, y, salt) * 4.999) as usize];
    let s = |v: u8| (f32::from(v) * f).round().clamp(0.0, 255.0) as u8;
    [s(c[0]), s(c[1]), s(c[2]), 255]
}

/// A face's brightness: lighter on top, darker below and behind.
fn light(side: Side) -> f32 {
    match side {
        Side::Up => 1.12,
        Side::Down => 0.7,
        Side::Back => 0.88,
        _ => 1.0,
    }
}

/// Paints `rect` of face `f` in material `c`: noise, the face's light, its outer columns darker.
fn cloth(img: &mut Image, f: &Face, rect: [u32; 4], c: [u8; 3], salt: u32) {
    let [x0, y0, x1, y1] = rect;
    for y in y0..y1 {
        for x in x0..x1 {
            let edge = x == f.rect[0] || x + 1 == f.rect[2];
            let k = light(f.side) * if edge { 0.86 } else { 1.0 };
            img.fill([x, y, x + 1, y + 1], tone(c, k, x, y, salt));
        }
    }
}

/// One texel of material `c` at brightness `k`.
fn px(img: &mut Image, x: u32, y: u32, c: [u8; 3], k: f32) {
    img.fill([x, y, x + 1, y + 1], tone(c, k, x, y, 7));
}

/// The inner body's face `f` (12 rows): the coat, a lighter chest, a V neck showing skin with criss-cross lacing,
/// folds on the sides and back.
fn coat_body(img: &mut Image, f: &Face, coat: [u8; 3]) {
    let [x0, y0, x1, _] = f.rect;
    cloth(img, f, f.rect, coat, 1);
    if matches!(f.side, Side::Up | Side::Down) {
        return;
    }
    let mid = (x0 + x1) / 2;
    if f.side == Side::Front {
        for y in y0..y0 + 3 {
            for x in x0 + 1..x1 - 1 {
                px(img, x, y, coat, 1.1);
            }
        }
        // the V neck, partly under the nose: skin on rows 0 to 3, narrowing
        for (y, half) in [(y0, 2), (y0 + 1, 2), (y0 + 2, 1), (y0 + 3, 1)] {
            for x in mid - half..mid + half {
                px(img, x, y, SKIN, 1.0);
            }
        }
        // the lacing from the bottom of the V down to the belt: tan crosses, dark eyelets either side
        for (i, y) in (y0 + 4..y0 + 9).enumerate() {
            let cross = if i % 2 == 0 { [mid - 1, mid] } else { [mid, mid - 1] };
            px(img, cross[0], y, TAN, 1.0);
            px(img, cross[1], y, coat, 0.55);
            if i % 2 == 0 {
                px(img, mid - 2, y, coat, 0.6);
                px(img, mid + 1, y, coat, 0.6);
            }
        }
    } else {
        for y in y0 + 1..y0 + 11 {
            px(img, mid, y, coat, 0.86);
        }
    }
}

/// The outer jacket's face `f`: only the belt (rows 9 and 10) and, in front, a square iron buckle; clear elsewhere,
/// so the coat shows through.
fn belt(img: &mut Image, f: &Face) {
    if matches!(f.side, Side::Up | Side::Down) {
        return;
    }
    let [x0, y0, x1, _] = f.rect;
    cloth(img, f, [x0, y0 + 9, x1, y0 + 10], LEATHER, 3);
    cloth(img, f, [x0, y0 + 10, x1, y0 + 11], DARK_LEATHER, 3);
    if f.side == Side::Front {
        let mid = (x0 + x1) / 2;
        // a small frame, 4 wide and 3 high, its middle dark
        img.fill([mid - 2, y0 + 8, mid + 2, y0 + 11], tone(IRON, 1.0, mid, y0, 9));
        img.fill([mid - 1, y0 + 9, mid + 1, y0 + 10], tone(DARK_LEATHER, 0.7, mid, y0, 9));
        img.fill([mid - 2, y0 + 10, mid + 2, y0 + 11], tone(IRON, 0.75, mid, y0, 10));
    }
}

/// The inner leg (12 rows): the coat under the skirt, dark trousers from row 5, a brown boot on rows 10 and 11.
fn leg(img: &mut Image, f: &Face, coat: [u8; 3]) {
    let [x0, y0, x1, y1] = f.rect;
    match f.side {
        Side::Up => cloth(img, f, f.rect, coat, 1),
        Side::Down => cloth(img, f, f.rect, DARK_LEATHER, 10),
        _ => {
            cloth(img, f, [x0, y0, x1, y0 + 5], coat, 1);
            cloth(img, f, [x0, y0 + 5, x1, y1 - 2], TROUSERS, 8);
            cloth(img, f, [x0, y1 - 2, x1, y1 - 1], BOOT, 10);
            cloth(img, f, [x0, y1 - 1, x1, y1], DARK_LEATHER, 12);
        }
    }
}

/// The outer pants: the coat's skirt to the knee (rows 0 to 4) with a tan hem on row 4; in front the coat opens
/// between the legs: the inner column is clear (the trousers show) and the next one is tan trim (the left leg
/// mirrors these texels). The boot's folded cuff on rows 8 and 9. Clear elsewhere.
fn pants(img: &mut Image, f: &Face, coat: [u8; 3]) {
    if matches!(f.side, Side::Up | Side::Down) {
        return;
    }
    let [x0, y0, x1, _] = f.rect;
    cloth(img, f, [x0, y0, x1, y0 + 4], coat, 2);
    cloth(img, f, [x0, y0 + 4, x1, y0 + 5], TAN, 5);
    for y in y0..y0 + 5 {
        match f.side {
            Side::Front => {
                px(img, x1 - 2, y, TAN, 0.95);
                img.fill([x1 - 1, y, x1, y + 1], [0; 4]);
            }
            Side::Back => px(img, x0 + 1, y, coat, 0.84),
            _ => {}
        }
    }
    cloth(img, f, [x0, y0 + 8, x1, y0 + 9], BOOT_CUFF, 11);
    cloth(img, f, [x0, y0 + 9, x1, y0 + 10], BOOT_CUFF, 12);
    for x in x0..x1 {
        px(img, x, y0 + 9, BOOT_CUFF, 0.82);
    }
}

/// The inner sleeve (8 rows): dark cloth.
fn sleeve(img: &mut Image, f: &Face) {
    cloth(img, f, f.rect, SLEEVE, 4);
}

/// The hand box (4 rows): the sleeve runs on over its top 2 rows, a short skin-coloured hand below.
fn hand(img: &mut Image, f: &Face) {
    let [x0, y0, x1, y1] = f.rect;
    match f.side {
        Side::Up => {}
        Side::Down => cloth(img, f, f.rect, SKIN, 18),
        _ => {
            cloth(img, f, [x0, y0, x1, y0 + 2], SLEEVE, 4);
            cloth(img, f, [x0, y0 + 2, x1, y1], SKIN, 18);
        }
    }
}

/// The outer sleeve: the shoulder pad, a cap over the top and rows 0 to 2 (a light top row, rivets, a dark lower
/// edge), and one wide tan band round the elbow on rows 5 and 6. Clear elsewhere. A chestplate covers the pads as it
/// covers the sleeve.
fn pad(img: &mut Image, f: &Face) {
    match f.side {
        Side::Up => cloth(img, f, f.rect, PAD_LIGHT, 14),
        Side::Down => {}
        _ => {
            let [x0, y0, x1, _] = f.rect;
            cloth(img, f, [x0, y0, x1, y0 + 1], PAD_LIGHT, 14);
            cloth(img, f, [x0, y0 + 1, x1, y0 + 2], PAD, 13);
            cloth(img, f, [x0, y0 + 2, x1, y0 + 3], PAD_DARK, 15);
            for x in (x0 + 1..x1.saturating_sub(1)).step_by(2) {
                img.fill([x, y0 + 1, x + 1, y0 + 2], RIVET);
            }
            cloth(img, f, [x0, y0 + 5, x1, y0 + 7], TAN, 5);
        }
    }
}

/// The placeholder clothing with coat cloth `coat`. The head, the hat and the hands stay clear.
pub fn clothing(tree: &ModelPart, coat: [u8; 3]) -> Image {
    let mut img = Image::clear(TEXTURE);
    for f in faces(tree, "") {
        if f.rect[0] == f.rect[2] || f.rect[1] == f.rect[3] {
            continue;
        }
        match f.part.as_str() {
            "body" => coat_body(&mut img, &f, coat),
            "body/coat" => belt(&mut img, &f),
            "right_arm" | "left_arm" if f.rect[3] <= 34 => sleeve(&mut img, &f),
            "right_arm" | "left_arm" => hand(&mut img, &f),
            "right_arm/sleeve" | "left_arm/sleeve" => pad(&mut img, &f),
            "right_leg" | "left_leg" => leg(&mut img, &f, coat),
            "right_leg/pants" | "left_leg/pants" => pants(&mut img, &f, coat),
            "body/quiver" => {
                cloth(&mut img, &f, f.rect, LEATHER, 16);
                let [x0, y0, x1, _] = f.rect;
                cloth(&mut img, &f, [x0, y0 + 1, x1, y0 + 2], DARK_LEATHER, 17);
            }
            _ => {}
        }
    }
    img
}
