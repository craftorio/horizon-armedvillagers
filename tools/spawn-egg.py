"""Draws the guard spawn egg, 16 x 16: an egg in the guard's coat brown, lit from the top left, with iron-grey spots.

Our own art (the owner, 2026-12-09). Run: python3 tools/spawn-egg.py
"""

from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parent.parent / "assets/armed_villagers/textures/item/guard_spawn_egg.png"
# the coat (clothing_plains): dark to light
BROWN = [(52, 27, 14), (96, 49, 25), (125, 79, 62), (150, 102, 80), (178, 130, 104)]
# iron: dark to light
IRON = [(92, 92, 96), (140, 140, 146), (196, 196, 200), (232, 232, 236)]
# the spots, as (x, y) cells
SPOTS = {(6, 3), (7, 3), (6, 4), (10, 5), (11, 5), (10, 6), (4, 7), (5, 7), (5, 8), (8, 8), (9, 8), (8, 9),
         (11, 10), (12, 10), (11, 11), (6, 11), (7, 11), (7, 12)}


def inside(x: float, y: float) -> bool:
    """An egg: narrower at the top, rows 1 to 14."""
    cy = 8.3
    ry = 7.2 if y < cy else 6.2
    dy = (y - cy) / ry
    rx = 5.9 if y >= cy else 5.9 - 1.6 * (cy - y) / ry
    return dy * dy + ((x - 7.5) / rx) ** 2 <= 0.92


def main() -> None:
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    cells = {(x, y) for x in range(16) for y in range(16) if inside(x, y)}
    for x, y in cells:
        edge = any((x + dx, y + dy) not in cells for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
        # light from the top left: 0 dark .. 1 light
        light = max(0.0, min(1.0, 1.0 - ((x - 4.0) + (y - 3.0)) / 16.0))
        if (x, y) in SPOTS:
            shade = IRON[min(3, int(light * 3.99))]
        else:
            shade = BROWN[1 + min(3, int(light * 3.99))]
        if edge:
            shade = BROWN[0] if (x, y) not in SPOTS else IRON[0]
        im.putpixel((x, y), shade + (255,))
    # a small highlight
    for p in ((5, 3), (4, 4)):
        if p in cells:
            im.putpixel(p, BROWN[4] + (255,))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    im.save(OUT)
    print(OUT)


if __name__ == "__main__":
    main()
