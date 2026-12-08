#!/usr/bin/env python3
"""The guard's clothing and hair, sampled from the owner's reference picture (made by the owner, so its pixels may be
used; docs/clothing-layout.md).

    python3 -I tools/clothing-from-reference.py <guard-villager-hair-reference.png>

Run it after `make clothing-art` (which writes the template and the eye patch): it overwrites every
clothing_<type>.png and the hair of head_hair_*.png in assets/armed_villagers/textures/entity/guard/.

The reference shows the figure flat from the front and the back (top right) and from both sides (bottom right). Each
view is cut into a texel grid (16 x 34 for front and back: arms, body and head, legs; the side views head 8, arm and
leg 4 wide) and the centre of each block is sampled. The grids are written onto the faces of the villager-layout
texture: the inner layer gets every texel, the outer layer (`model::OUTER`) only the parts that stand out: the
pads and the elbow band, the belt and buckle, the skirt with its trim and hem, the boot cuffs. The coat's cloth takes
the robe colour of each villager type (`TYPE_COATS`). Needs Pillow.
"""

import os
import sys

from PIL import Image

GUARD = os.path.join(os.path.dirname(__file__), '..', 'assets', 'armed_villagers', 'textures', 'entity', 'guard')
ROWS = 34
# (x0, x1, y0, y1) of each flat view in the 1254 x 1254 reference
FRONT, BACK = (652, 870, 58, 524), (953, 1166, 57, 525)
# grid row -> y in the side views: where each part begins
SIDE_ROWS = [(0, 588), (10, 714), (13, 768), (16, 816), (17, 837), (20, 891), (22, 918), (25, 954), (26, 972),
             (28, 1020), (30, 1047), (31, 1056), (34, 1099)]
SIDES = {'a': {'head': (705, 841), 'limb': (730, 805)}, 'b': {'head': (982, 1114), 'limb': (1012, 1085)}}
# The coat colour of each villager type: the main robe colour of vanilla's own type texture
# (assets/minecraft/textures/entity/villager/type/<type>.png, the robe's front and the body's front; the most common
# cloth colours, averaged). Only these values are taken; no vanilla texture is shipped. The coat's sampled shades are
# mapped onto them, so the shading stays.
TYPE_COATS = {
    'plains': (0x6E, 0x50, 0x4A),
    'desert': (0xD1, 0xA3, 0x65),
    'jungle': (0xDB, 0xAC, 0x3A),
    'savanna': (0x80, 0x1F, 0x2A),
    'snow': (0xCA, 0xC0, 0xA1),
    'swamp': (0x46, 0x58, 0x28),
    'taiga': (0x55, 0x3A, 0x30),
}


def sample(im, x0, x1, y0, y1, cols, rows):
    """The median colour of the middle of each of cols x rows blocks of the box."""
    tw, th = (x1 - x0 + 1) / cols, (y1 - y0 + 1) / rows
    grid = []
    for r in range(rows):
        row = []
        for c in range(cols):
            cx, cy = int(x0 + (c + 0.5) * tw), int(y0 + (r + 0.5) * th)
            box = [im.getpixel((cx + dx, cy + dy)) for dx in range(-3, 4) for dy in range(-3, 4)]
            row.append(tuple(sorted(p[i] for p in box)[len(box) // 2] for i in range(3)))
        grid.append(row)
    return grid


def side_y(r):
    """The side views are drawn to another scale than the front: the y of a grid row's middle, from the rows where
    the head, the pad, the band, the hand, the hem, the cuff and the boot begin."""
    for (r0, y0), (r1, y1) in zip(SIDE_ROWS, SIDE_ROWS[1:]):
        if r0 <= r < r1:
            return y0 + (r - r0) / (r1 - r0) * (y1 - y0)
    return SIDE_ROWS[-1][1]


def side_grid(im, view, part, cols):
    x0, x1 = SIDES[view][part]
    tw = (x1 - x0 + 1) / cols
    grid = []
    for r in range(ROWS):
        cy = int(side_y(r + 0.5))
        row = []
        for c in range(cols):
            cx = int(x0 + (c + 0.5) * tw)
            box = [im.getpixel((cx + dx, cy + dy)) for dx in range(-3, 4) for dy in range(-2, 3)]
            row.append(tuple(sorted(p[i] for p in box)[len(box) // 2] for i in range(3)))
        grid.append(row)
    return grid


def front_to_right(g):
    """A side grid with the guard's front on the right (as a right side face reads), from the head's brow."""
    dark = lambda p: sum(p) < 200
    left = sum(dark(g[4][c]) for c in range(3))
    right = sum(dark(g[4][c]) for c in range(5, 8))
    return g if right >= left else [row[::-1] for row in g]


def is_hair(p):
    r, g, b = p
    return 0x60 <= r <= 0xC8 and 0x38 <= g <= 0x80 and b <= 0x48 and r - b > 0x40


class Tex:
    def __init__(self, img):
        self.img = img

    def put(self, x, y, p):
        self.img.putpixel((x, y), (*p, 255))

    def block(self, u, v, grid, rows, cols, keep=lambda r, c: True):
        for i, r in enumerate(rows):
            for j, c in enumerate(cols):
                if keep(r, c):
                    self.put(u + j, v + i, grid[r][c])


def lum(p):
    return 0.3 * p[0] + 0.59 * p[1] + 0.11 * p[2]


def is_coat(p):
    """The coat's cloth: a mid red-brown; not the tan trim or lacing, not grey, not skin, not dark leather."""
    r, g, b = p
    return r - b > 30 and 60 < r < 190 and g < 110 and sum(p) > 120


def is_tan(p):
    return p[0] > 190 and p[1] > 130


# where the coat lies on the front and back grids: the body without the belt rows, and the skirt on the legs
COAT_ROWS = set(range(10, 17)) | {20, 21} | {22, 23, 24}
TRIM_ROWS = set(range(10, 26))


def recolour(grid, target, ref_lum, cols=range(4, 12), rows=COAT_ROWS):
    """The grid with its coat texels' shades mapped onto `target`; on a light coat the tan trim and lacing a little
    darker, so they still stand out."""
    light = lum(target) > 140
    out = [list(row) for row in grid]
    for r in range(len(grid)):
        for c in cols:
            p = grid[r][c]
            if r in rows and is_coat(p):
                k = lum(p) / ref_lum
                out[r][c] = tuple(min(255, round(v * k)) for v in target)
            elif light and r in TRIM_ROWS and is_tan(p):
                out[r][c] = tuple(round(v * 0.78) for v in p)
    return out


def clothing(front, back, side_r, side_l, target, ref_lum):
    img = Image.new('RGBA', (64, 64), (0, 0, 0, 0))
    t = Tex(img)
    tf = recolour(front, target, ref_lum)
    tb = recolour(back, target, ref_lum)
    sr = recolour(side_r, target, ref_lum, range(0, 4), {22, 23, 24})
    sl = recolour(side_l, target, ref_lum, range(0, 4), {22, 23, 24})
    body, sleeve, hand, leg = range(10, 22), range(10, 18), range(18, 22), range(22, 34)
    # the body (16, 20), 8 x 12 x 6: front cols 4..11; the sides from the front and back edge columns
    t.block(22, 26, tf, body, range(4, 12))
    t.block(36, 26, tb, body, range(4, 12))
    for i, r in enumerate(body):
        for k in range(6):
            t.put(16 + k, 26 + i, (tb[r][11] if k < 3 else tf[r][4]))
            t.put(30 + k, 26 + i, (tf[r][11] if k < 3 else tb[r][4]))
    for x in range(22, 38):
        for y in range(20, 26):
            t.put(x, y, tf[10 + (y - 20) // 3][7])
    # the outer jacket (0, 38): the belt and buckle, rows 7 to 9 of the body
    belt = range(17, 20)
    t.block(6, 44 + 7, tf, belt, range(4, 12))
    t.block(20, 44 + 7, tb, belt, range(4, 12))
    t.block(0, 44 + 7, [[row[11 - (5 - k) // 2] for k in range(6)] for row in tb], belt, range(6))
    t.block(14, 44 + 7, [[row[4 + k // 2] for k in range(6)] for row in tb], belt, range(6))
    # the right arm (44, 22) and its hand (44, 38); the left arm mirrors it
    t.block(48, 26, tf, sleeve, range(0, 4))
    t.block(56, 26, tb, sleeve, range(12, 16))
    t.block(44, 26, sr, sleeve, range(0, 4))
    t.block(52, 26, sl, sleeve, range(0, 4))
    t.block(48, 42, tf, hand, range(0, 4))
    t.block(56, 42, tb, hand, range(12, 16))
    t.block(44, 42, sr, hand, range(0, 4))
    t.block(52, 42, sl, hand, range(0, 4))
    for x in range(52, 56):
        for y in range(38, 42):
            t.put(x, y, tf[21][1])
    pad_top = tf[10][1]
    for x in range(48, 52):
        for y in range(22, 26):
            t.put(x, y, pad_top)
    # the outer sleeve (44, 46): the pad (rows 0..2) and the elbow band (rows 5, 6)
    out_rows = [10, 11, 12, 15, 16]
    keep = lambda r, c: r in out_rows
    t.block(48, 50, tf, sleeve, range(0, 4), keep)
    t.block(56, 50, tb, sleeve, range(12, 16), keep)
    t.block(44, 50, sr, sleeve, range(0, 4), keep)
    t.block(52, 50, sl, sleeve, range(0, 4), keep)
    for x in range(48, 52):
        for y in range(46, 50):
            t.put(x, y, pad_top)
    # the right leg (0, 22): front cols 4..7, back cols 8..11 of the back view
    t.block(4, 26, tf, leg, range(4, 8))
    t.block(12, 26, tb, leg, range(8, 12))
    t.block(0, 26, sr, leg, range(0, 4))
    t.block(8, 26, sl, leg, range(0, 4))
    for x in range(8, 12):
        for y in range(22, 26):
            t.put(x, y, tf[33][5])
    # the outer pants (28, 46): the skirt with its trim and hem (rows 0..3) and the boot cuff (rows 6, 7)
    skirt = lambda r, c: r in (22, 23, 24, 25, 28, 29)
    front_open = lambda r, c: skirt(r, c) and not (r < 25 and c == 7)
    t.block(32, 50, tf, leg, range(4, 8), front_open)
    t.block(40, 50, tb, leg, range(8, 12), skirt)
    t.block(28, 50, sr, leg, range(0, 4), skirt)
    t.block(36, 50, sl, leg, range(0, 4), skirt)
    return img


def hair(img, front, back, side_r, side_l):
    """The hair on the hat (32, 0), 8 x 10 x 8: the top, the back to row 7, the sides above the ear line (rows 0 to
    4) and a fringe on rows 0 to 2 of the front, above the brow; only texels that are hair. The head itself stays
    the villager's (the owner, 2026-12-08: no hair on the face or the cheeks)."""
    t = Tex(img)
    for x in range(32, 64):
        for y in range(0, 18):
            img.putpixel((x, y), (0, 0, 0, 0))
    head = range(0, 10)
    front_hair = lambda r, c: is_hair(front[r][c]) and r < 3
    t.block(40, 8, front, head, range(4, 12), front_hair)
    t.block(56, 8, back, head, range(4, 12), lambda r, c: r < 8)
    t.block(32, 8, side_r, head, range(0, 8), lambda r, c: r < 5 and is_hair(side_r[r][c]))
    t.block(48, 8, side_l, head, range(0, 8), lambda r, c: r < 5 and is_hair(side_l[r][c]))
    for x in range(40, 48):
        for y in range(0, 8):
            t.put(x, y, back[7 - y][4 + (x - 40)])


def main():
    im = Image.open(sys.argv[1]).convert('RGB')
    front = sample(im, *FRONT, 16, ROWS)
    back = sample(im, *BACK, 16, ROWS)
    # side view a and b: limbs 4 wide; the guard's right side is the one whose front is on the right
    head_a = front_to_right(side_grid(im, 'a', 'head', 8))
    head_b = front_to_right(side_grid(im, 'b', 'head', 8))
    limb_a = side_grid(im, 'a', 'limb', 4)
    limb_b = side_grid(im, 'b', 'limb', 4)
    coat = [front[r][c] for r in COAT_ROWS for c in range(4, 12) if is_coat(front[r][c])]
    ref_lum = sum(lum(p) for p in coat) / len(coat)
    for name, target in TYPE_COATS.items():
        clothing(front, back, limb_a, limb_b, target, ref_lum).save(os.path.join(GUARD, f'clothing_{name}.png'))
    for face in ('plain', 'patch'):
        path = os.path.join(GUARD, f'head_hair_{face}.png')
        img = Image.open(path).convert('RGBA')
        hair(img, front, back, head_a, head_b)
        img.save(path)


if __name__ == '__main__':
    main()
