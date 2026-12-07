//! The clothing art made from the model (built only for the tests and `make clothing-art`) (change `look-villager-skin`, design D7): a template that shows where each
//! face of each box reads the 64 x 64 texture, and our placeholder clothing in each uniform colour. Pure: it reads
//! the baked model, so the art always matches it. The placeholder follows the style of the owner's tunic reference
//! (a laced tunic, a belt with an iron buckle, shoulder pads, dark sleeves with a leather band, boots), drawn
//! by this code; no pixel of the reference, of vanilla or of the original mod is in it.

use mod_api::ModelPart;

use super::model::TEXTURE;
use super::passes::UNIFORMS;

/// An RGBA image, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub size: u32,
    pub px: Vec<[u8; 4]>,
}

impl Image {
    pub fn clear(size: u32) -> Self {
        Self {
            size,
            px: vec![[0; 4]; (size * size) as usize],
        }
    }
    pub fn get(&self, x: u32, y: u32) -> [u8; 4] {
        self.px[(y * self.size + x) as usize]
    }
    fn set(&mut self, x: u32, y: u32, c: [u8; 4]) {
        if x < self.size && y < self.size {
            self.px[(y * self.size + x) as usize] = c;
        }
    }
    /// Fills `x0..x1` x `y0..y1`.
    pub fn fill(&mut self, [x0, y0, x1, y1]: [u32; 4], c: [u8; 4]) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.set(x, y, c);
            }
        }
    }
    /// The bytes, RGBA row by row.
    pub fn bytes(&self) -> Vec<u8> {
        self.px.iter().flatten().copied().collect()
    }
}

/// Which way a face looks, by its normal (the model's +y is down, its front towards -z).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Up,
    Down,
    Front,
    Back,
    Left,
    Right,
}

/// One face of a box: its part's path, which way it looks, and the texels it reads (`x0, y0, x1, y1`).
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub part: String,
    pub side: Side,
    pub rect: [u32; 4],
}

fn side(normal: [f32; 3]) -> Side {
    let [x, y, z] = normal;
    if y.abs() >= x.abs() && y.abs() >= z.abs() {
        // a model's +y is down: the face at the box's least y looks up
        if y < 0.0 { Side::Up } else { Side::Down }
    } else if z.abs() >= x.abs() {
        if z < 0.0 { Side::Front } else { Side::Back }
    } else if x < 0.0 {
        Side::Right
    } else {
        Side::Left
    }
}

/// Every face of every box of `tree` (`path` is its own path, empty for the root).
pub fn faces(tree: &ModelPart, path: &str) -> Vec<Face> {
    let t = TEXTURE as f32;
    let mut out: Vec<Face> = tree
        .polygons
        .iter()
        .map(|p| {
            let us = p.vertices.map(|v| (v.u * t).round() as u32);
            let vs = p.vertices.map(|v| (v.v * t).round() as u32);
            Face {
                part: path.to_owned(),
                side: side(p.normal),
                rect: [
                    *us.iter().min().unwrap(),
                    *vs.iter().min().unwrap(),
                    *us.iter().max().unwrap(),
                    *vs.iter().max().unwrap(),
                ],
            }
        })
        .collect();
    for (name, child) in tree.children() {
        let child_path = if path.is_empty() {
            name.to_owned()
        } else {
            format!("{path}/{name}")
        };
        out.extend(faces(child, &child_path));
    }
    out
}

/// `c` times `f`, opaque.
fn shade(c: [u8; 3], f: f32) -> [u8; 4] {
    let s = |v: u8| (f32::from(v) * f).round().clamp(0.0, 255.0) as u8;
    [s(c[0]), s(c[1]), s(c[2]), 255]
}

/// A part's colour in the template, from its path.
fn part_colour(part: &str) -> [u8; 3] {
    let h = part
        .bytes()
        .fold(2166136261u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16777619));
    [
        64 + (h & 0x7F) as u8,
        64 + ((h >> 8) & 0x7F) as u8,
        64 + ((h >> 16) & 0x7F) as u8,
    ]
}

fn side_shade(side: Side) -> f32 {
    match side {
        Side::Up => 1.3,
        Side::Down | Side::Back => 0.7,
        _ => 1.0,
    }
}

/// The template: each face of each box of `tree` in its part's colour, lighter on top, darker below and behind.
pub fn template(tree: &ModelPart) -> Image {
    let mut img = Image::clear(TEXTURE);
    for f in faces(tree, "") {
        img.fill(f.rect, shade(part_colour(&f.part), side_shade(f.side)));
    }
    img
}

const IRON: [u8; 3] = [150, 150, 156];
/// The pads' copper, as vanilla's copper block: orange-brown, with a lighter edge on top.
const COPPER: [u8; 3] = [184, 98, 64];
const COPPER_LIGHT: [u8; 3] = [228, 140, 96];
const LEATHER: [u8; 3] = [92, 60, 34];
const BAND: [u8; 3] = [196, 160, 112];
const SLEEVE: [u8; 3] = [58, 52, 50];

/// The placeholder clothing in tunic colour `tunic`: on the robe a tunic laced at the neck, with a belt and an iron
/// buckle and a light hem; dark sleeves with a leather band; copper shoulder pads; dark trousers and boots on the
/// legs; a leather quiver. The head, the hat, the hands and the body under the robe stay clear.
pub fn clothing(tree: &ModelPart, tunic: [u8; 3]) -> Image {
    let mut img = Image::clear(TEXTURE);
    for f in faces(tree, "") {
        let [x0, y0, x1, y1] = f.rect;
        let k = side_shade(f.side).min(1.15);
        match f.part.as_str() {
            "body/jacket" => {
                img.fill(f.rect, shade(tunic, k));
                if matches!(f.side, Side::Up | Side::Down) {
                    continue;
                }
                // the robe is 20 rows: the body's 12, then 8 over the legs
                img.fill([x0, y0 + 9, x1, y0 + 10], shade(LEATHER, k));
                img.fill([x0, y1 - 1, x1, y1], shade(BAND, k));
                if f.side == Side::Front {
                    let mid = (x0 + x1) / 2;
                    img.fill([mid - 1, y0 + 9, mid + 1, y0 + 11], shade(IRON, 1.0));
                    for (i, row) in (y0 + 1..y0 + 7).enumerate() {
                        let x = if i % 2 == 0 { mid - 1 } else { mid };
                        img.fill([x, row, x + 1, row + 1], shade(BAND, 1.0));
                    }
                }
            }
            "right_arm" | "left_arm" if y1 <= 34 => {
                img.fill(f.rect, shade(SLEEVE, k));
                if !matches!(f.side, Side::Up | Side::Down) {
                    img.fill([x0, y1 - 3, x1, y1 - 2], shade(BAND, k));
                }
            }
            "right_leg" | "left_leg" => {
                img.fill(f.rect, shade(SLEEVE, k * 0.9));
                if !matches!(f.side, Side::Up | Side::Down) {
                    img.fill([x0, y1 - 4, x1, y1], shade(LEATHER, k));
                    img.fill([x0, y1 - 4, x1, y1 - 3], shade(BAND, k * 0.8));
                } else if f.side == Side::Down {
                    img.fill(f.rect, shade(LEATHER, 0.6));
                }
            }
            p if p.ends_with("shoulderPad_right") || p.ends_with("shoulderPad_left") => {
                img.fill(f.rect, shade(COPPER, k));
                if f.side == Side::Up {
                    img.fill(f.rect, shade(COPPER_LIGHT, 1.0));
                } else if f.side != Side::Down {
                    img.fill([x0, y0, x1, y0 + 1], shade(COPPER_LIGHT, k));
                }
            }
            "body/quiver" => img.fill(f.rect, shade(LEATHER, k)),
            _ => {}
        }
    }
    img
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
