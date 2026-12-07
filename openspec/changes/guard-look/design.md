# Design: guard look

Short names as in `proposal.md` (`O/`, `OJ/`, `OT/`, `H/`, `HV/`, `HD/`, `M/`). Every claim about Horizon below
was read in `H/` at `45808d0`; nothing of it has been run on wasm yet. Each one that matters is proven first by
the spike (D6).

## Context

- A guard is a `minecraft:villager` with the tag `armed_villagers:guard` (`M/src/rules.rs:49`), armed each level
  tick (`M/src/server.rs:219-222`, `97-125`). Tags are server-side; the client does not see them.
- The villager renderer has no armour layer and draws the main-hand item in crossed arms. A guard looks like a
  farmer in iron.
- The mod is wasm (`M/README.md:1-12`), side `both` (`M/horizon-mod.toml`). The package build copies `assets/`
  into the `.hmod` (`../craftorio-launcher/scripts/horizon-mods.sh:48`).

## D1. Which villagers are guards: a synced attachment

The server sets an attachment on each guard:

```text
armed_villagers:guard_look  (sync: true, codec, copy_on_death: false)
  variant:    String  the villager type without namespace ("plains", "taiga"...)
  aggressive: bool    Mob.isAggressive, as the server reads it
  swings:     u32     a counter, one more for each hit the guard lands
```

- `AttachmentType` with `sync: true` sends the value to the clients that see the holder; it needs a codec
  (`H/crates/horizon-mod-runtime/src/attachments.rs:364-391`). The Backpacks mod uses the same pattern for a
  mob's worn look (`../horizon-backpacks/src/worn/look.rs:81-91`), read on the client with `query`
  (`../horizon-backpacks/src/worn/layer.rs:94-100`).
- When: where the guard tag is set (`M/src/server.rs:244,286`) and in the per-tick arm pass for guards from before
  this change (`M/src/server.rs:219-222`). It writes only when the value changes (`get_existing` first), so it does
  not send a sync each tick.
- `variant`: the server reads `merchant_villager_type` (`HV/host/merchants.rs:57-61`) through the merchant
  handle it already uses (`M/src/server.rs:81-83`). It is in the attachment, so the client needs one read less.
- `aggressive`: `mob_is_aggressive` is server-only (`HV/host/mobs.rs:123-127`); the client has no read of it.
- `swings`: the client has no read of a mob's attack swing (`MobRender`, `HV/game.rs:435-464`, has none; no
  hook tells of an arm swing of a mob). `living_damage_post` already sees each hit with its causing entity
  (`M/src/server/alert.rs:31-49`); a hit whose attacker is a guard queues `swings + 1` for the next level tick.
  The client starts a 6-tick swing when the counter changes, so it may start one or two ticks late, never cut
  (the owner's rule: animations late, not cut).

Options not taken: the tag (not synced); a mod payload to clients (wasm payloads to clients are not yet checked,
`../craftorio-launcher/docs/mod-api-native-vs-wasm.md:42-43`). Fallback in D7.

## D2. The client cache, filled once a tick

`client_tick_post` (`HV/hooks/client_tick_post.rs:3-13`) reads, for each row of the attachment (`query`), the
entity and its equipment, and keeps a map `entity id -> GuardView` in a `Mutex` static:

- the attachment's value, and the tick when `swings` last changed;
- the six equipment stacks (`living_equipment`, side both, `HV/host/living.rs:186-195`), and for each armour piece
  its texture, dye and glint (D5), worked out here, not each frame;
- entries for entities that left are dropped.

Why a tick and not a frame: an entity layer gets no host (`HV/client/entity_layers.rs:39-40`), and 20 reads a
second cost less than 60.

## D3. How the villager is replaced: hide its parts, draw in a layer

| Option | Shadow, name tag, leash | Death tilt, bed | Calls each frame | Proven on wasm |
|---|---|---|---|---|
| A. `render_living_pre` cancels and draws all | lost (`HD/client/model-drawing.md:282-286`) | by hand from `MobRender.death_time`; no sleep state | 1 per mob in view | the hook is in the wire tests |
| B. pre hides the villager parts, a layer draws ours | kept | free in `model_frame` | 2 per mob + 1 per villager | to prove |
| C. `register_entity_renderers` for villagers | kept | own | 1 per villager | replaces every villager, not one (`mod-api-native-vs-wasm.md:114`) |

**Choice: B.** For a guard in the cache:

1. `render_living_pre` (`HV/hooks/render_living_pre.rs:4-29`) calls `hidden.hide_named` for the villager's five
   top parts: `head`, `body`, `arms`, `right_leg`, `left_leg` (a part takes its children: hat, hat rim, nose,
   jacket). A frame takes 8 names (`HD/client/model-drawing.md:302-307`). The villager's type, profession and level
   layers draw on the hidden parts, so they vanish too (`model-drawing.md:310-312`).
2. `render_worn_equipment` hides `MainHand`, `OffHand` and the four armour slots
   (`HD/client/model-drawing.md:344-376`), because held items and armour keep every part.
3. A layer on `minecraft:villager` (`register_entity_layers`, `HV/client/entity_layers.rs:41-66`) draws our
   model. `draw.model_frame()` (`HV/host/draw.rs:398-417`) moves it into vanilla's model frame, with the scale,
   the death tilt, the bed and the upside-down turn already done. The layer reads the pose from
   `LivingRenderState` (`HV/client/entity_renderers.rs:31-70`): head turn and pitch, walk position and speed,
   death time, `has_red_overlay`, `pose`, `bed_orientation`.

For any other mob the hooks return at once. A baby, or a villager not in the cache, is left alone.

Option A is the fallback (D7).

## D4. The model

The geometry is the original's (`OJ/client/models/GuardModel.java:26-56`, MIT), rebuilt with the API's builders
(`HV/client/model_layers.rs`: `MeshDefinition`, `CubeListBuilder`, `PartPose`, `LayerDefinition`, texture 128 x
128). Parts: `body`, `head` (children `nose`, `hat`), `right_arm` (child `shoulderPad_left`), `left_arm` (child
`shoulderPad_right`), `right_leg`, `left_leg`, and `quiver` under `body`. Boxes, texture offsets, mirror flags and
deformations as in the original, lines 29-54.

- Built and baked once in the guest: `LayerDefinition::bake_root` is plain Rust in the API
  (`HV/client/model_layers.rs:489-504`), no host call. No `bake_layer` and no `register_layer_definitions` needed.
- Drawn with `draw.model_part(part, sprite, tint)` (`HV/host/draw.rs:586-598`). Scale 0.9375 as the original
  (`OJ/client/renderer/GuardRenderer.java:69-72`), applied after `model_frame` if the villager's own scale is not
  already the same (the spike checks).
- Texture: `armed_villagers:entity/guard/guard` and the biome one `armed_villagers:entity/guard/<type>`, files
  under `assets/armed_villagers/textures/entity/guard/`. A model sprite is looked up in the atlas
  (`H/crates/horizon-client/src/game/modding/native_block_entity_draw.rs:1444`), which takes every `entity/` sprite
  (`H/crates/horizon-client-render/src/gfx/core_models.rs:540-545`). A type with no texture (a mod's villager
  type) draws `plains`, as the original (`GuardRenderer.java:203-208`).
- Visible parts: shoulder pads when the chest slot is empty (`GuardRenderer.java:105`); the quiver when the main
  hand holds a bow or crossbow (`GuardRenderer.java:96,104`).

### The pose, a pure function

`pose(state, view) -> Poses` sets each part's rotation from the frame, with unit tests. Our own code of vanilla's
humanoid behaviour and the original's additions:

- head: turn and pitch from `y_rot`, `x_rot` (degrees to radians);
- legs and arms swing with the walk: legs `cos(pos * 0.6662) * 1.4 * speed`, arms the opposite phase, half as
  far;
- idle: arms sway a little with `age`;
- an item in a hand: that arm forward (`x * 0.5 - pi / 10`);
- aggressive, a weapon in the main hand, not swinging: main arm raised, `x_rot = -1.8`
  (`OJ/client/models/GuardModel.java:70-72,105-111`);
- swing: 6 ticks from the cache's swing tick, the main arm and the body turn as a humanoid's attack swing;
- hurt: `has_red_overlay` tints the model red if the draw has no hurt overlay of its own (the spike checks);
- death, sleep, upside down: done by `model_frame`.

## D5. Armour and items

- **Model.** The original's armour mesh (`OJ/client/models/GuardArmorModel.java:21-33`): a humanoid mesh with
  its head 8 x 8 x 8 at `y -10` and a hat over it, deformation 0.5 for the inner layer (leggings) and 1.0 for the
  outer (`OJ/client/GuardClientEvents.java:45`), texture 64 x 32. Two trees, baked once. Each frame they copy the
  body's part poses.
- **Parts by slot**, as vanilla's armour layer: head: head and hat; chest: body and both arms; legs (inner): body
  and both legs; feet (outer): both legs. Only the parts of worn slots go into the tree that is sent (D8).
- **Texture.** From the stack's `minecraft:equippable` component, `asset_id` (`minecraft:iron` ->
  `minecraft:entity/equipment/humanoid/iron`, leggings `.../humanoid_leggings/iron`), the paths the client uses
  itself (`H/crates/horizon-client/src/mobs/render.rs:3282`). Worked out in the cache (D2), with the dye
  (`minecraft:dyed_color`, as a tint) and `foil` (`HV/content/resource.rs:216-220`).
- **Glint.** `draw.set_glint(true)` before a piece with foil, false after (`HV/host/draw.rs:388-396`).
- **Trims** are left out (vanilla draws no trim on a mob's armour either, `HD/client/model-drawing.md:369-370`).
- **Items in hand.** At the arm: the arm's own move and turn, then turn -90 on x and 180 on y, then
  `(±1/16, 0.125, -0.625)`, as a humanoid's item layer does; then `draw.item(stack, ThirdPersonRightHand or
  ThirdPersonLeftHand, None, seed)` (`HV/host/draw.rs:480-511`, `HV/item/types.rs:649-670`). The shield is a
  special item model; the spike checks it draws.

## D6. Proof first: the spike

Each step is a small task with a game check, on a wasm build, before the next one. A step that fails goes to its
fallback (D7) and is reported to the owner before more work.

| Step | Proves | Check in game |
|---|---|---|
| S1 | The pre hook on wasm; `hide_named` of the 5 names; our own sprite from `assets/` | every guard is drawn as one cube with the guard texture, no villager; plain villagers unchanged |
| S2 | The synced attachment on wasm: set on the server, seen by a client that joins later and by one that walks up | S1 reads the cache, not a hard-coded rule; a guard far away when the player joins shows the cube when the player comes near |
| S3 | An entity layer on wasm; `model_frame`; `model_part` of a 128 x 128 tree | the full guard model, standing, in the layer; death tilt and a sleeping guard right |
| S4 | Equipment on the client; armour textures by asset id; glint; `draw.item` of a sword and a shield | iron armour, an enchanted piece shining, sword and shield in hand |
| S5 | The cost | D8 |

The rest (pose, swing, aggressive, variants, config) comes after S5.

## D7. Fallbacks

- **Hiding fails** (unknown names, or refused on wasm): option A. Pre cancels the villager draw and draws the
  model, armour and items in the pre hook, in the model frame made by hand (`draw.scale([1, -1, -1])`,
  `draw.translate([0, -1.501, 0])`, `HV/host/draw.rs:586-598`). Death tilt from `MobRender.death_time`; a sleeping
  guard is not cancelled (it shows as a villager). Shadow and name tag are lost.
- **The layer fails on wasm**: draw in the pre hook as above, but keep the hiding (shadow and name tag stay).
- **Our model cannot be drawn** (`model_part` or our sprite fails): no hiding; a layer (or the pre hook) draws the
  armour pieces and the sword over the plain villager, fitted to the villager's own parts.
- **The attachment does not sync**: the client takes a villager that wears a chestplate or a helmet as a guard
  (vanilla villagers wear none); the variant comes from `client_merchant(..).villager_type` (`HV/host/merchants.rs:16-27,57-61`);
  no aggressive arm and no swing.
- **Equipment is not readable on the client**: the server puts a summary of the six slots (item id, asset id,
  dye, foil) into the attachment.

## D8. The cost of per-frame wasm calls

Each frame, for each living entity in view, the game calls a listening mod's `render_living_pre` and
`render_worn_equipment` (`H/crates/horizon-client/src/game/modding/native_mob_draw.rs:212-260`). With this
mod that is 2 wasm calls for every mob in view, plus 1 layer call for each villager. A non-guard returns at once.

A guard costs more. `ModelPart` crosses the boundary as JSON on every `model_part` call
(`HV/client/model_layers.rs:548-553,767-777`): every polygon, 4 vertices each. Estimate: the guard body is about
11 boxes, 66 faces, near 17 KB; each armour tree about 11 KB; two texture passes of the body. About 40 to 50 KB
a guard a frame, written by the guest and parsed by the game. 20 guards at 60 frames: near 50 MB of JSON a second.
This estimate is the main risk of the change.

Measure (task 6.2): a test world with 0, 10, 20 and 40 guards in view, the same scene with the look on and off
(the client config), frame time from the F3 screen and the client's log, on the owner's kind of machine. Server
`/modprofile` measures only native mods (`HD/native-mods/15-measuring-mod-calls.md:26`), so it does not help here.

Budget: the look may add at most 1 ms a frame with 20 guards in view. Ways to stay under it, in order:

1. Send only what is drawn: the body tree without hidden parts, armour trees with only the worn slots' parts.
2. Merge base and biome textures (open question 1): one body pass, not two.
3. Round the polygon numbers before sending (fewer JSON digits), if the API keeps the tree as built.
4. A distance limit (open question 2).
5. A Horizon change (D9, H1), the real fix, put off unless 1 to 4 are not enough.

## D9. Horizon changes (none made here)

Each one has a workaround in the mod and is put off. The main session records them in
`../craftorio-launcher/docs/horizon-fork.md` (task 9.1).

- **H1. Model parts cross wasm as JSON each draw.** A host-kept model (register a `LayerDefinition` once, then
  draw by id with only the part poses) would cut the cost to some hundred bytes. Workaround: D8 points 1 to 4.
- **H2. No client read of a mob's attack swing, aggressive flag or item use.** `MobRender`
  (`HV/game.rs:435-464`) and `LivingRenderState` have none; `mob_is_aggressive` is server-only. Workaround: the
  attachment (D1).
- **H3. No helper that draws worn vanilla armour on a mod's model** (`mod-api-native-vs-wasm.md:112-113`).
  Workaround: our armour drawer (D5).
- **H4. No measure of a wasm mod's client hooks** (`/modprofile` is native only). Workaround: frame time with the
  look on and off.

## D10. Art and credits

- Copied from `OT/` (All Rights Reserved, private use, the owner's decision): `guard.png` and
  `guard_variants/guard_{desert,jungle,plains,savanna,snow,swamp,taiga}.png`, all 128 x 128, into
  `assets/armed_villagers/textures/entity/guard/` as `guard.png` and `<type>.png`. Nothing else of `O/` assets.
- `docs/replace-before-public.md` lists each copied file: our path, the original path, the commit, and "redraw".
  The repository goes public only when the list is empty.
- `NOTICE.md`: the model geometry and the guard's poses come from seymourimadeit's Guard Villagers (MIT, Copyright
  (c) 2023-2026 seymourimadeit), `GuardModel.java`, `GuardArmorModel.java`, `GuardRenderer.java`; the textures are
  theirs, All Rights Reserved, used privately until redrawn.

## D11. Client config

Removed by the owner (2026-12-08, after the cost check): guards always use the look; there is no client config.
What follows was the first plan.

`armed_villagers-client.toml`, `ConfigKind::Client` (`HV/game.rs:227-238`): `[look] enabled = true`. Off: the
hooks return at once and guards look like villagers. Read once at start (a client config is read when the game
starts). If the owner wants a distance limit (open question 2), `max_distance` goes here.

## Code layout

All new client code under `src/look/` (each file at most 400 lines): `mod.rs` (hooks), `mark.rs` (the attachment
type and the server's writes), `cache.rs` (D2), `model.rs` (D4 mesh), `pose.rs` (pure pose, with tests),
`armour.rs` (D5), `draw.rs` (layer and item draws). The server side gets only the calls to `mark.rs` in
`src/server.rs` and `src/server/alert.rs`.
