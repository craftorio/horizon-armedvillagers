//! The template made from the model (built only for the tests and `make clothing-art`; change `look-villager-skin`,
//! design D7): where each face of each box reads the 64 x 64 texture. Pure: it reads the baked model, so the art
//! always matches it. The placeholder clothing is `cloth.rs`, the faces `face.rs`.

use mod_api::ModelPart;

use super::model::TEXTURE;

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

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
