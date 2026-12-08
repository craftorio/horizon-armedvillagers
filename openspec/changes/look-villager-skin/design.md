# Design: look variant A and kept models

Short names as in `proposal.md` (`H/`, `HC/`, `HV/`, `HD/`, `M/`, `L/`, `VR/`). Every claim about Horizon was read
at `45808d0`.

## Context

- Today the guard layer bakes the body (four forms) and four armour trees once in the guest
  (`M/src/look/draw.rs:30-36,117-121`), sets the poses by name (`draw.rs:44-52`) and calls `model_part` for the
  body and each armour layer (`draw.rs:130`, `M/src/look/armour.rs:99-115`).
- `model_part` takes the tree (`HV/host/draw.rs:586`); on the game side it looks up the sprite in the atlas and
  walks the tree (`HC/game/host/draw.rs:455-458`, `HC/game/modding/native_block_entity_draw.rs:1437-1451`,
  `1530-1560`). On wasm the tree crosses as JSON: `ModelPart` has a hand-written JSON `Wire`
  (`HV/client/model_layers.rs:552-553,768-777`).
- The sprite is looked up by name on each draw, and the tree's UVs are 0..1 of its own texture: a tree does not
  depend on the loaded resources.

## H1 options

| Option | What a frame sends | Works at run time | Proven on wasm |
|---|---|---|---|
| A. Draw a layer registered at start by id (`register_layer_definitions`) with poses | id + poses | no: the table is fixed once at start (`HC/mobs/model_layers.rs:33-55`, a `OnceLock`) and baked per call (`native_block_entity_draw.rs:1462-1465`) | the hook was never run on wasm |
| B. **Keep a tree at run time, draw by handle with poses** | handle + poses | yes | needs this change |
| C. No engine change: draw each box with `cube` calls from the guest | 6 faces a box, about 13 boxes, 3 passes | yes | yes, but about 40 calls a guard a pass |

**Choice: B.** It follows a pattern the engine already has: dynamic textures are made at run time by the calling
mod, named in its namespace, counted in its budget and kept through resource reloads
(`HC/game/modding/native_dynamic_textures.rs:1-8,15-25`, `HD/how-to/client/dynamic-textures.md`). A mod can keep
a tree it built, one from `bake_layer`, or one from its own registered layer. A stays a possible later addition.

## D1. The calls (vocab)

In `HV/host/draw.rs`, `DrawClientHost` (`:6`), beside `bake_layer` (`:23`), both "Side: client",
`#[access(WorldOnly)]` as `create_dynamic_texture` (`HV/host/client_render.rs:85`):

```rust
fn keep_model(&mut self, id: &Identifier, part: &ModelPart) -> Result<KeptModel, KeptModelError>;
fn free_model(&mut self, id: &Identifier) -> Result<(), KeptModelError>;
```

In `BlockEntityDrawContext` (`HV/host/draw.rs:329`), beside `model_part` (`:586`):

```rust
fn kept_model(&mut self, model: KeptModel, parts: &[PartOverride], sprite: &str, tint: u32) -> bool;
```

New `Wire` types in a new file `HV/client/kept_models.rs` (exported as `model_layers` types are), each
`#[non_exhaustive]` with a constructor:

```rust
pub struct KeptModel { pub handle: u32, pub parts: u32 }            // parts: how many the tree has
pub struct PartOverride { pub index: u32, pub pose: PartPose, pub visible: bool }
pub enum KeptModelError { NotOwned, TooManyParts, TooManyPolygons, NotFinite, OverBudget, Unknown }
pub const KEPT_MODEL_MAX_PARTS: u32 = 256;
pub const KEPT_MODEL_MAX_POLYGONS: u32 = 8192;       // one tree
pub const KEPT_MODEL_MOD_MODELS: u32 = 256;          // one mod
pub const KEPT_MODEL_MOD_POLYGONS: u32 = 65_536;     // one mod, all trees
```

And a pure helper on `ModelPart` (`HV/client/model_layers.rs`, no host call): `part_index(&self, path: &str) ->
Option<u32>` with `path` like `head/hat`; the root is 0, then each part in depth-first order of `children()`
(`model_layers.rs:626`). The game flattens a kept tree with the same function, so the guest and the game agree.

Meaning, written in the doc comments:

- `keep_model`: the game keeps a copy of `part` (its pose at that moment, `visible`, `skip_draw`, polygons and
  children) under `id`, owned by the calling mod. The same id again replaces the tree and answers the same handle.
  A handle is never reused in a session; after `free_model` it draws nothing.
- `kept_model`: draws as `model_part` would draw a copy of the kept tree in which each listed part has `pose` (as
  `load_pose`, `model_layers.rs:656`) and `visible`. The kept tree does not change. Unlisted parts draw as kept.
  If an index is listed twice, the last one wins. `set_glint`, `set_light` and `model_frame` act on it as they do
  on `model_part`.
- Refusals: `keep_model`: `NotOwned` for an id outside the mod's namespaces or in `minecraft`, `TooManyParts`,
  `TooManyPolygons`, `NotFinite` for a number that is not finite, `OverBudget` past a mod limit; nothing is kept.
  `free_model`: `NotOwned`, `Unknown`. `kept_model` answers false and draws nothing for an unknown or freed
  handle, an unknown sprite, an index not below `parts`, more than `KEPT_MODEL_MAX_PARTS` overrides, or a pose
  number that is not finite.

Change in the code (coder, 2026-12-08): `KeptModelError` has a seventh variant, `Unavailable`, for a host that does
not draw (a server, a test host without a client). Every error type of the vocab needs one for `NoBackend`; the
design's six variants had none.

Cost of a body draw over wasm: 7 overrides of about 41 bytes, a sprite name, a handle: about 330 bytes, against
about 14 KB of JSON today.

## D2. Where it lives (game)

- A field `kept_models: KeptModels` on `Game`, beside `dynamic_textures` (`HC/game.rs:1581-1583`), in a new module
  `HC/game/modding/kept_models.rs` (the store, pure, unit tested) and `native_kept_models.rs` (the three `Game`
  methods the generated forwarders call, as `bake_layer` is called, `native_block_entity_draw.rs:1462`).
- Owner: `mod_api::content::crash::current_native_mod()`, as dynamic textures do
  (`native_dynamic_textures.rs:22`); the hook dispatcher marks each listening mod (`HV/runtime.rs:290-303`). No
  owner (a call outside any mod's hook): `NotOwned`. Namespaces: the mod id and its manifest `namespaces`, the
  same check as dynamic textures.
- Kept form: a flat list of parts (parent index, kept pose, `visible`, `skip_draw`) and their polygons with
  positions already divided by 16. Memory at the limits: about 5 MB a mod.
- Lifetime: until `free_model` or the game's end. A resource reload, a new renderer, leaving and joining worlds do
  not touch it (it holds no sprite and no GPU data). A disabled wasm mod's models stay until the game ends (they
  are small and nobody draws them).
- Draw: `&Game` is enough (`HC/game/host/draw.rs:318-321`): the store is read only while drawing.

## D3. One render path

`draw_model_part` (`native_block_entity_draw.rs:1530-1548`) and `part_transform` (`:1551`) stay as they are, so
`model_part`'s output stays bit for bit. The kept draw is a new function beside them that walks the flat list with
a matrix stack, takes each part's pose from the override table or the kept pose, applies the same
`part_transform` steps, and emits the same `draw.quad` per polygon; then `draw.glint_from(start)` as
`native_draw_model_part` does (`:1448-1449`). A unit test draws one tree both ways (no overrides, and with
overrides against a tree posed with `load_pose`) and compares the vertices exactly, with the hand-worked test
of `:2969-3030` as the model.

## D4. Proof, tests, docs, upstream

- **Old calls unchanged.** As `archers` design D2: `cargo run -q -p horizon-mod-api --example wire_layouts` before
  and after (`H/crates/horizon-mod-api/examples/wire_layouts.rs:1-6`). The diff may show only `count` + 3 and three
  new keys (`keep_model`, `free_model`, `kept_model`); `core` and every other key the same. Also
  `tools/ci/surface_report.py` if it runs locally.
- **Generated code.** The host forwarders and the wasm glue are generated (`HV/exports/generated_host.rs`,
  `H/crates/horizon-mod-api-gen/src/wire/mod.rs:23-33`); the coder runs the generator as `H/AGENTS.md` says and
  `tools/ci/check_api_boundary.py`.
- **Tests.** Store unit tests (owner, replace keeps handle, free, limits, non-finite); `part_index` tests; the
  same-vertices test (D3); a wire loopback test (`H/crates/horizon-mod-wasm/wire-loopback/tests/wire_loopback/`,
  beside `entity_layers.rs`) that keeps a tree and draws it with overrides over the wasm boundary; a daily test
  (`#[ignore = "daily"]`, as `a_registered_layer_bakes_and_draws_before_and_after_a_reload`,
  `native_block_entity_draw.rs:3034-3035`): a kept tree draws the same before and after a resource reload. Its
  row goes in a new focused file `tools/ci/ignored-tests/daily-horizon-client-kept-models.txt` (`H/AGENTS.md:71-73`).
- **Docs.** The doc comments; the "Entity model layers" notes (`HV/hooks/register_layer_definitions.rs:11-37`)
  get a paragraph; `HD/how-to/client/model-drawing.md` a section "Models the game keeps" (when to use it, the
  example of a layer that keeps its tree in `client_tick_post` and draws by handle, limits, lifetime, the import
  refusal on older engines); `HD/how-to/client/entity-layers.md` a pointer.
- **Upstream.** One commit on our fork. For the merge request the main session re-applies it on
  `gitlab/main` (the fork base differs by 52 commits, `L/docs/horizon-fork.md:16-18`), runs the same checks there,
  and opens a draft merge request from `gitlab-craftorio` with our numbers (open question 6).

## D5. The model: the guard's shape on the villager's UV layout

Facts from vanilla's models in `VR/entity-models.json` (`minecraft:villager#main`,
`minecraft:zombie_villager#main` and its armour layers) and the texels of `VR/assets/minecraft/textures/entity/
villager/`. Texture 64 x 64. "Net" is the box's area on the texture, from its texture origin.

| Part (parent) | Box: origin, size, grow | Texture origin | Net | From |
|---|---|---|---|---|
| `head` (root, pose 0, 1, 0) | -4, -11, -4; 8 x 10 x 8 | 0, 0 | 0..32 x 0..18 | villager head; the guard's pivot (`M/src/look/model.rs:26-33`) |
| `nose` (head, pose 0, -3, 0) | -1, -1, -6; 2 x 4 x 2 | 24, 0 | 24..32 x 0..6 | villager nose, same place |
| `hat` (head) | -4, -11, -4; 8 x 10 x 8, grow 0.51 | 32, 0 | 32..64 x 0..18 | villager hat (the type hoods: snow, desert, swamp, savanna, taiga have texels here) |
| `body` (root) | -4, 0, -3; 8 x 12 x 6 | 16, 20 | 16..44 x 20..38 | villager body: 6 deep, not the guard's 4 |
| `jacket` (body) | -4, 0, -3; 8 x 20 x 6, grow 0.05 | 0, 38 | 0..28 x 38..64 | villager robe; grow as the zombie villager (question 2) |
| `right_arm` (root, pose -5, 2, 0) | sleeve -3, -2, -2; 4 x 8 x 4; hand -3, 6, -2; 4 x 4 x 4 | sleeve 44, 22; hand 44, 38 | 44..60 x 22..34; 44..60 x 38..46 | villager sleeve; hand from the crossed-arms bar |
| `left_arm` (root, pose 5, 2, 0) | sleeve -1, -2, -2; hand -1, 6, -2; mirrored | as right | as right | mirrored as vanilla's left arm |
| `right_leg` (root, pose -1.9, 12, 0) | -2, 0, -2; 4 x 12 x 4 | 0, 22 | 0..16 x 22..38 | villager leg |
| `left_leg` (root, pose 1.9, 12, 0) | same, mirrored | 0, 22 | same | villager leg |
| `shoulderPad_right` (left_arm), `shoulderPad_left` (right_arm) | as now (`model.rs:86-104`) | 28, 46 | 28..50 x 46..55 | the guard's pads, new place |
| `quiver` (body) | as now (`model.rs:51-60`) | 32, 0 | 32..52 x 0..15 | the guard's quiver, in the hat's area (question 3) |

Why the arm is two boxes: a 4 x 12 x 4 arm from (44, 22), as the zombie villager has it, reads rows 34..38, and the
villager texture is clear there (0 of 64 texels opaque; in the type layers 0, jungle 2), so the hand would be a
hole. The bar of the crossed arms (40, 38) is opaque where the hand box reads (all 96 texels of its faces, base
and all seven types). Both boxes go in one `CubeListBuilder` with two `tex_offs` (`model_layers.rs:188-210`).

Left out: vanilla's `hat_rim` (16 x 16 x 1 at 30, 47): no texel there in the base or any type layer; only
profession layers use it.

**Armour** stays as `M/src/look/armour.rs` with two numbers from vanilla's zombie villager armour layers
(question 1): the chestplate's `body` grows 1.1 (z ±3.1, over the body's ±3 and the robe's ±3.05), the boots
grow 1.1. Head, arms and leggings stay. Pads show without a chestplate, as now.

## D6. Three passes

| Pass | Sprite | Overrides beyond the pose |
|---|---|---|
| 1 | `entity/villager/villager` | pads and quiver hidden |
| 2 | `entity/villager/type/<type>`, plains for a type vanilla has none for (the seven names, `HC/mobs/render.rs:1026-1034`) | pads and quiver hidden |
| 3 | `armed_villagers:entity/guard/clothing_<colour>` | `hat` hidden; pads shown without a chestplate; quiver shown with a bow or crossbow |

The hurt tint goes on all three. Each pass is one `kept_model` call with the same pose list plus the visibility.
Sprite names as the engine names vanilla's (no namespace, `HC/mobs/render.rs:1027`).

Coplanar faces: a later pass must win over an earlier one on the same face. Check: task 5.3. Fallback with no
engine change: keep two more copies of the body tree grown by 0.01 and 0.02 for passes 2 and 3 (three kept
models instead of one).

## D7. The clothing texture

Change in the code (coder, 2026-12-08, the owner's extra wish): several colours, one for each village (a uniform).
Each colour is its own texture, `clothing_<colour>.png`, made by the same script, not one texture tinted: a tinted
pass would tint the iron pads, the belt and the buckle too, so it would need a fourth pass, while a texture each
costs nothing at draw time. The colours are blue, red, green, brown and black (`passes::UNIFORMS`); the server
config `[look] uniforms` lists the ones in use; a village takes one from a hash of its remembered place
(`rules::uniform`), and the guard's mark carries it to the client (`Uniform`). The template and art code is
`M/src/look/art.rs` (not `template.rs`), built for the tests only.

64 x 64, `assets/armed_villagers/textures/entity/guard/clothing_<colour>.png`, the same layout as D5. For the artist
(`M/docs/clothing-layout.md`, written by the coder from this list):

- The robe (`jacket`, 0..28 x 38..64) is the outermost box of the body: the tunic, the belt and a cloak go there.
  The `body` net (16..44 x 20..38) is under the robe; paint it only where the robe of the type layer is clear.
- Sleeves on 44..60 x 22..34, cuffs and hands on 44..60 x 38..46, legs on 0..16 x 22..38.
- Pads on 28..50 x 46..55 (both pads share it; one is mirrored). Quiver on 32..52 x 0..15.
- Leave the head (0..32 x 0..18) clear: the villager's face shows through. The hat area is the quiver's.
- A clear texel shows the passes below it.

**Template and placeholder**, made by code that reads the model, so they always match it:
`M/src/look/template.rs`, a pure function that paints each face of each box of the body tree (one colour a part,
lighter for top, darker for bottom and back), with unit tests; two `#[ignore]` tests write
`docs/art/clothing-template.png` and `assets/.../clothing.png` (the placeholder of question 8: robe front and back
dark blue on the upper 12 rows, a brown belt on row 9 of them, grey pads, clear elsewhere). `make clothing-art`
runs both. `png` is a dev-dependency only. No vanilla texel goes into either file.

## D8. Measuring

As `guard-look` task 6.2: an offscreen client 960 x 540 on this Mac, `horizon-ctl bench 10`, the render thread's
"prepare" phase, 3 runs each, the same test world, 20 guards in view, against 20 plain villagers.

| Run | Engine | Mod | Expect |
|---|---|---|---|
| E0 | `45808d0` | `main` today (`guard-look`) | about +15 ms (task 6.2) |
| E1 | H1 | the same `.hmod`, not rebuilt | the same as E0: old calls unchanged |
| E2 | H1 | old look, drawn by handle (task 3.3) | the gain of H1 alone |
| E3 | H1 | variant A, three passes | the result; budget 1 ms over plain villagers |

Also a measure test in the engine (ignored, as the `measure_*` tests of `H/crates/horizon-mod-wasm/src/
module_cache_tests.rs:322`): 1000 draws of the guard's tree over the wasm loopback, `model_part` against
`kept_model`.

## D9. Mod code

New `M/src/look/kept.rs` (handles in a static; keeping in `client_tick_post` once, before the cache is filled,
`M/src/look/mod.rs:68-70`; the override list from `Poses` by index, pure, with tests; on a refusal one log line and
the old `model_part` path). `model.rs` is the D5 tree (one form, pads and quiver hidden per draw, so `bake()`'s
four forms go). `draw.rs` and `armour.rs` call `kept_model`. `variant_sprite` (`mod.rs:20-28`) becomes the type
sprite. `template.rs` is new. Each file at most 400 lines.

## Changes after the owner's look review (2026-12-08)

The owner looked at the variant A screenshots and changed the look; the plan above stays for the engine (H1) and
the passes, these points replace it where they differ:

- **No robe.** The guard model has no `jacket`: the original guard has none and the owner's references are a
  player-like body. The coat's skirt is painted on the upper legs, so it splits with the legs. The armour's boots
  go back to vanilla's 1.0 (they grew 1.1 only to lie over the robe); the chestplate's body keeps 1.1 over the
  6 deep villager body.
- **No pad boxes.** The shoulder pads are painted on the sleeves' top rows, grey iron (copper for a while; the
  owner's final word is grey iron, as on the references). A chestplate covers them as it covers the sleeves.
- **The coat follows the owner's references** (`horizon-work/art-refs/armed-villagers/guard-coat-reference.png`,
  `guard-villager-head-reference.png`, made by the owner): a brown coat with a laced V neck, a belt with a square
  iron buckle, tan trim, dark sleeves with tan bands, cuffed boots, five-tone noise per material
  (`src/look/cloth.rs`).
- **The villager type colours the coat, not the village.** The `[look] uniforms` config and the `Uniform` mark field
  are gone; the clothing sprite is chosen by the villager type. After small tints and a short return to five
  village colours, the owner's final word: the coat takes the main robe colour of vanilla's own type texture (only
  the RGB values, in `tools/clothing-from-reference.py`), the sampled shading mapped onto it.
- **Heads.** The face variants are only `plain` and `patch` (a weaponsmith-style eye patch); beard, moustache,
  stubble and scar were dropped. A second, independent variant is the hair (`bald` or `hair`, after the owner's
  hair reference). Both are kept in tags and drawn in one head pass from `head_<hair>_<face>.png`. The head
  texture is its own file, so the hair does not conflict with the quiver on the clothing's hat place; the quiver
  stays.
- **Outer layer, as a player skin.** The model has a second layer (`model::OUTER`): the jacket and the pants grown
  0.25, the sleeves 0.5, on the robe's free place of the texture, drawn only in the clothing pass; the hair lies on
  the villager's hat box (+0.51) in the head pass. They are parts of the same kept tree, so a guard still costs one
  layer call; the added polygons are not measured yet.
- **The art is sampled from the owner's reference** (`tools/clothing-from-reference.py`, the second step of
  `make clothing-art`): the flat front, back and side views of `guard-villager-hair-reference.png` are cut into
  texel grids and written onto the faces. The code-drawn art stays as the first step and the fallback.
- **Hair only on the hat** (the owner, 2026-12-08): the head stays the villager's; the hair covers the top, the back,
  the sides above the ear line and a fringe above the brow; no hair on the face or the cheeks.
- **The eye patch covers the eye.** Vanilla's villager face has its brow on row 5 and its eyes on row 6 (columns 1-2
  and 5-6); the patch covers columns 1-3 on rows 5-7, and its strap runs diagonally across the forehead to the left
  temple and round the head, as the weaponsmith's. The first patch sat on the brow (rows 3-5).
- **Outer layer under armour.** Armour grows 1.0 (the chest body 1.1), more than the outer layer (0.25 and 0.5), so
  it covers the outer layer as on a player; nothing is hidden. Checked in game, shaders off and on.

## Code swap (2026-12-08): no code of seymourimadeit's Guard Villagers

The owner wants no code of the original Java mod (seymourimadeit's Guard Villagers) kept; it stays an idea
reference only. These points replace the plan where they differ:

- **Armour.** The four armour trees are vanilla's own zombie villager layers (`minecraft:zombie_villager#helmet`,
  `#chestplate`, `#leggings`, `#boots`), baked by `ClientHost::bake_layer` in the first client tick and kept with
  `keep_model` like the body. They are cut for the villager's 10 tall head and 6 deep body, as our model is. The
  armour textures, the dye of leather and the glint are as before. The armour trim is not drawn: the API gives no
  way to read a piece's trim to a custom draw (`render_worn_equipment` hides or tints a slot only), as it did not
  before. If the game has no such layer the guards go without armour and the mod logs it once.
- **Outer layer under armour (corrects the point above).** Vanilla's chestplate body is 6.2 deep (+-3.1), the coat 6.5
  (+-3.25), so the coat would show through the chestplate's front and back. The chestplate's body is drawn 1.1 times
  deeper (`armour::CHEST_DEPTH`, a z scale in the part's pose), which clears the coat by 0.16 texel. The leggings and
  the boots lie outside the pants, the arms outside the sleeves, as they are.
- **Helmet on our head pivot (corrects the point above, 2026-12-09).** The helmet did not lie outside the hat as it
  was. Our head turns about y 1 (its box -11..-1), vanilla's villager head about y 0 (box -10..0), and vanilla's
  helmet box (-11..-1, 8 + 2 tall, 10 wide) is cut for vanilla's pivot. Drawn with our head's pose it sat one texel
  low: its top at -10, on the head's top (-10, the same depth: the flicker the owner saw), and 0.51 under the hat's
  top (-10.51, so the type layer's hat showed through). `armour::fit_helmet` moves the helmet's head and its parts
  up by `armour::HEAD_PIVOT` (1 texel) in the head's frame when it is baked: its top is at -11, 1 texel over the
  head and 0.49 over the hat, its rim 1 texel over the chin, as on vanilla's zombie villager; it turns with the head
  about our pivot. Nothing is hidden and nothing is raised beyond vanilla's place. The layers, inside out, with
  their reach from the part's middle (texels): head 4 / top 10, hat 4.51 / 10.51, helmet 5 / 11; body 3 (z),
  coat 3.25, chestplate 3.41; arm 2, sleeve 2.5, chestplate arm 3; leg 2, pants 2.25, leggings 2.6, boots 3.1
  (tests in `look/armour_tests.rs`).
- **Weapon pose.** `pose.rs` has its own weapon pose, in the spirit of vanilla's vindicator and zombie attack pose
  and with angles of our own: the sword low at rest (the arm -0.2 rad, the sword leaning 35 degrees to the ground),
  up and ready in a fight (-1.2 rad, the sword upright, the shield arm forward), and a swing in three beats (wind-up
  overhead -1.75 rad, strike down to -0.05, return) with a body turn. Pure functions: `weapon_pitch`,
  `weapon_tilt`.
- **A frozen guard is calm.** A mob's aggressive flag is cleared by the goal that set it; a guard whose AI is off
  (`NoAI`, as in a test scene) keeps the flag for ever and was drawn with a raised weapon. The mark now says
  aggressive only when the AI is on (`mark::fighting`).
- **No quiver and no pad boxes.** The quiver part, its pass logic and its place on the texture are gone; there are
  no archers in this mod, and the pads are painted. The hat is still left out of the clothing pass (the head pass
  draws it).
- **Draw order** is our own: the body passes (skin, type layer, clothing, head), the armour from head to feet, then
  the item in the main hand and in the off hand.

## D10. Bug fixes of 2026-12-08: the look that flickered, and the sleeper

- **The cache kept only what a frame had asked for.** The cache was rebuilt each client tick from the villagers that
  the render hooks had asked about since the last tick. When two ticks ran between two frames (a slow frame, a
  screenshot), the second tick saw nobody, the cache was empty, and the next frame drew every guard as a plain
  villager (arms crossed, sword at the face) until a tick read the marks again. In a test scene a guard in view
  showed the vanilla look on 14 of 29 frames. Now a guard stays in the cache as long as its mark exists (the tick
  drops only guards whose mark is gone), and a guard that a frame did not ask for is read once, when it is new. A
  guard that comes into view, is teleported there or is re-equipped has its entry already, so the look is there on
  the first frame it is drawn.
- **A sleeper has no weapon and rests its arms.** The layer takes the sleep state from the render state (`pose` is
  `Sleeping`, or the bed's direction is set). A sleeping guard is posed at rest (arms at its sides, no sway, no raised
  sword) and its sword and shield are not drawn: held items in a bed stuck up through the covers. Vanilla's villager
  crosses its arms in a part of its own; our model has two separate arms, so they lie at the sides.
- **The bed.** The model frame of the game turns and moves the body by the bed's direction for any model. A guard and
  a plain villager lie in the same place in all four directions (checked in game); the guard that lay on the floor
  beside its bed in one README shot was not seen again (not a steady state: in 4 directions, with and without the
  lantern between the beds, guards and plain villagers lie in the bed). Not explained; a plain villager was never
  seen off its bed either, so there is no sign that the engine is wrong or that the mod is.
