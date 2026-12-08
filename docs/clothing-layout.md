# The guard's clothing: layout for the artist

A guard is drawn in passes on one model (change `look-villager-skin`), the original guard's humanoid shape with the
villager's head and nose, no robe, two legs:

1. the vanilla villager skin, `entity/villager/villager`;
2. the vanilla type layer of its villager type, `entity/villager/type/<type>` (plains for a type vanilla has none
   for): its hat and hood show; our clothing covers its robe on the body and the legs;
3. within 32 blocks, our clothing, `assets/armed_villagers/textures/entity/guard/clothing_<type>.png`, one for each
   villager type (`plains`, `desert`, `jungle`, `savanna`, `snow`, `swamp`, `taiga`; plains for a type vanilla has
   none for). All seven are the same coat; only the coat's cloth takes the robe colour of vanilla's type texture (the owner,
   2026-12-08);
4. within 32 blocks, the head: hair and a face mark, see "Heads" below.

The vanilla textures are drawn by name, not shipped: a resource pack that changes villagers changes the guards'
heads and hats too. A clear texel (alpha 0) shows the passes below it.

## The texture

64 x 64, the vanilla villager's layout. `docs/art/clothing-template.png` shows each face of each box in its
part's colour (lighter on top, darker below and behind). Regions, in texels (x from, x to; y from, y to):

| Part | Place | What goes there |
|---|---|---|
| Body (8 x 12 x 6), inner | 16..44 x 20..38 | The coat's top: front 22..30 and back 36..44, sides 16..22 and 30..36, on rows 26..38; top 22..30 on rows 20..26. A V neck with lacing; the belt on rows 7 to 9 |
| Sleeves | 44..60 x 22..34 | Dark sleeves, the shoulder pad cap on the top 3 rows (grey, the same for every type; there are no pad boxes, so a chestplate covers them), a tan band round the elbow |
| Hands | 44..60 x 38..46 | The sleeve's end on the top 2 rows, then a skin-coloured hand |
| Legs (both, the left one mirrored) | 0..16 x 22..38 | 12 rows: the coat's skirt on rows 0..3 with a tan hem on row 3 and tan trim beside the inner edge of the front (the coat opens between the legs, and the skirt splits with the legs as they walk); dark trousers; a boot with a folded cuff on rows 6 and 7 |
| Outer layer (`model::OUTER`, as a player skin's second layer) | jacket 0..28 x 38..56, pants 28..44 x 46..62, sleeves 44..60 x 46..58 | Only what stands out: the belt and buckle (jacket, +0.25), the skirt with its trim and hem and the boot cuffs (pants, +0.25), the pad cap and the elbow band (sleeves, +0.5). Clear elsewhere, so the inner layer shows |
| Quiver | 32..52 x 0..15 | Drawn only on a guard with a bow or crossbow. It lies on the hat's place: the clothing pass never draws the hat; the type layers' hats and hoods stay |
| Head | 0..32 x 0..18 | Leave clear: the villager's face shows through |

## Heads

A guard has two head variants, chosen once each and kept in tags: the face `gv:f:<face>` (`plain`, or `patch`: one
eye under a patch on a strap, in the style of vanilla's weaponsmith; no beards or scars, by the owner) and the hair
`gv:h:<hair>` (`bald` as a villager, or `hair`: light brown shaggy hair with a fringe, after the owner's hair
reference). They are drawn in one pass of their own over the head within 32 blocks, under a helmet, from
`assets/armed_villagers/textures/entity/guard/head_<hair>_<face>.png` (no file and no pass for `bald` and
`plain`). Paint only the head's place (0..32 x 0..18): the top 8..16 x 0..8, the front 8..16 x 8..18 (10 rows: the
brow on row 3, the eyes on rows 4 and 5, the nose box over the middle of rows 7 to 9), the sides 0..8 and 16..24 on
rows 8..18, the back 24..32. The strap runs on row 3 and goes under the hair. The head texture is its own file, so
the hair does not take the quiver's place. A helmet hides the head pass where the helmet is opaque.

## Rebuild the art

Two steps, both in `make clothing-art` (`REF` is the owner's reference picture, by default
`../horizon-work/art-refs/armed-villagers/guard-villager-hair-reference.png`):

1. `cargo test clothing_art -- --ignored`: the code (`src/look/art.rs`, `src/look/cloth.rs`, `src/look/face.rs`)
   writes `docs/art/clothing-template.png`, a drawn placeholder of every `clothing_<type>.png`, and every
   `head_<hair>_<face>.png` (the eye patch on the head, a drawn placeholder of the hair on the hat).
2. `python3 -I tools/clothing-from-reference.py <REF>` overwrites every `clothing_<type>.png` and the hair of
   `head_hair_*.png` with texels sampled from the reference's flat views: front and back from the top-right pair,
   the sides of the head, arms and legs from the bottom-right pair. The inner layer takes every texel; the outer
   layer only the pad cap and elbow band, the belt and buckle, the skirt with its trim and hem, and the boot cuffs.
   The coat's cloth takes the main robe colour of each vanilla villager type texture (`TYPE_COATS`: the RGB values
   only), the sampled shades mapped onto it; on a light coat the tan trim and lacing are a little darker. The owner made the reference, so its pixels may be used.

To use drawn art instead, replace the PNG files in `assets/armed_villagers/textures/entity/guard/` with files of
the same names and size, and do not run `make clothing-art` again. No pixel of vanilla or of the original mod is in
the art.
