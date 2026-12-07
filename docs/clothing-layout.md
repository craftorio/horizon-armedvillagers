# The guard's clothing: layout for the artist

A guard is drawn in three passes on one model (change `look-villager-skin`):

1. the vanilla villager skin, `entity/villager/villager`;
2. the vanilla type layer of its villager type, `entity/villager/type/<type>` (plains for a type vanilla has none
   for): robes, and the hoods of snow, desert, swamp, savanna and taiga;
3. our clothing, `assets/armed_villagers/textures/entity/guard/clothing_<colour>.png`, in its village's uniform
   colour (`blue`, `red`, `green`, `brown`, `black`; the server config `[look] uniforms` lists the ones in use).

The vanilla textures are drawn by name, not shipped: a resource pack that changes villagers changes the guards
too. So the clothing must not repeat the villager skin. A clear texel (alpha 0) shows the passes below it.

## The texture

64 x 64, the vanilla villager's layout. `docs/art/clothing-template.png` shows each face of each box in its
part's colour (lighter on top, darker below and behind). Regions, in texels (x from, x to; y from, y to):

| Part | Place | What goes there |
|---|---|---|
| Robe (`body/jacket`, 8 x 20 x 6, the outermost box of the body) | 0..28 x 38..64 | The tunic, the belt, a cloak. Its 20 rows: the body's 12, then 8 over the legs. Front 6..14, back 20..28, sides 0..6 and 14..20, on rows 44..64; top 6..14 and bottom 14..22 on rows 38..44 |
| Body (under the robe) | 16..44 x 20..38 | Paint only where the robe of the type layer is clear; mostly leave it clear |
| Sleeves | 44..60 x 22..34 | Sleeves, cuffs, bands |
| Hands | 44..60 x 38..46 | Leave clear (the villager's hands show), or gloves |
| Legs (both, the left one mirrored) | 0..16 x 22..38 | Trousers and boots; the robe covers the top 8 rows of each leg |
| Shoulder pads (both, one mirrored) | 28..50 x 46..55 | Copper pads (the same for every colour); drawn only on a guard with no chestplate |
| Quiver | 32..52 x 0..15 | Drawn only on a guard with a bow or crossbow. It lies on the hat's place: the clothing pass never draws the hat, so our clothing has no hood; the type layers' hoods stay |
| Head | 0..32 x 0..18 | Leave clear: the villager's face shows through |

## Faces

A guard also has a face variant, chosen once and kept in a tag `gv:f:<variant>` (`beard`, `moustache`, `stubble`,
`scar`, or `plain` for none), drawn in a pass of its own over the head within 32 blocks, under a helmet:
`assets/armed_villagers/textures/entity/guard/face_<variant>.png`, the same 64 x 64 layout. Paint only the head's
place (0..32 x 0..18): the front 8..16 x 8..18 (10 rows: the eyes on rows 4 and 5 of it, the nose box over the
middle of rows 7 to 9), the sides 0..8 and 16..24 on rows 8..18, the back 24..32. Everything else stays clear. A
helmet hides the face where the helmet is opaque.

## Rebuild the art

The placeholder clothing, the faces and the template are made from the model by code (`src/look/art.rs`,
`src/look/face.rs`), so they always match it:

```sh
make clothing-art
```

It writes `docs/art/clothing-template.png`, every `clothing_<colour>.png` and every `face_<variant>.png`. To use
drawn art instead, replace the PNG files in `assets/armed_villagers/textures/entity/guard/` with files of the same
names and size, and do not run `make clothing-art` again (or remove those files from it).

The placeholder follows the style of the owner's tunic reference (a laced tunic, a belt with an iron buckle, copper
shoulder pads, dark sleeves with a leather band, boots); its source's licence is unknown, so no pixel of it is
copied.
