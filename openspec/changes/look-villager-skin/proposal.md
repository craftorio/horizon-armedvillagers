# Look variant A: the villager's own skin, our clothing, and a model kept by the game

Short names for paths in this change:

- `H/` is our Horizon fork `../horizon` at `45808d0` (`HORIZON_COMMIT`). `HC/` is `H/crates/horizon-client/src/`,
  `HV/` is `H/crates/horizon-mod-vocab/src/`, `HD/` is `H/docs/modding/src/`.
- `M/` is this repository. `L/` is `../craftorio-launcher`.
- `VR/` is the prepared vanilla resources `../horizon-work/resources/` (read only, for facts: model numbers and
  which texels of the vanilla textures are opaque). Nothing from there is copied into `M/`.

## Why

The guard look (change `guard-look`) works, but it has two problems:

1. **Cost.** Each `draw.model_part` call sends the whole `ModelPart` tree as JSON (`HV/client/model_layers.rs:552`,
   `768-777`). 20 guards in view add about 15 ms a frame, about 0.8 ms a guard (`guard-look/tasks.md` task 6.2);
   the budget is 1 ms for all 20.
2. **Art.** The seven guard textures are the original's, All Rights Reserved
   (`M/docs/replace-before-public.md`). The repository cannot go public with them.

The owner chose "variant A" (`L/docs/decisions.md`, 2026-12-08): keep the guard's humanoid shape, lay its UVs out
as the vanilla villager's, and draw three passes: vanilla `entity/villager/villager`, the vanilla type layer
`entity/villager/type/<type>`, and our own clothing layer. Three passes would triple the JSON cost, so variant A
comes with the engine change H1 (`L/docs/horizon-fork.md:81`): a model kept by the game, drawn by handle with
poses.

Why it exists (the game design rule): a guard must read as a villager of its village, armed; with vanilla's own
skin it now does, in every biome and with any resource pack that changes villagers. No other mod of ours draws
villagers. Overlaps: the vanilla zombie villager is the same idea (a villager body with arms at the sides); we use
its numbers (design D5).

## What changes

1. **Engine (our fork, one commit, upstream-friendly, H1).** Three new calls; no old call changes:
   - `ClientHost::keep_model(id, &ModelPart) -> Result<KeptModel, KeptModelError>`: the game keeps a copy of the
     tree under the calling mod's id `<namespace>:<path>` and answers a small handle. The same id again replaces the
     tree and keeps the handle.
   - `ClientHost::free_model(id) -> Result<(), KeptModelError>`.
   - `BlockEntityDrawContext::kept_model(model, parts: &[PartOverride], sprite, tint) -> bool`: draws the kept tree
     as `model_part` does (same quads, glint, light and model frame), with a pose and a `visible` flag for the
     parts listed, for this draw only.
   - A pure helper in the API, `ModelPart::part_index(path)`, gives the index a part has in the kept tree.
   - Limits per mod, errors by name, docs in `HD/`, tests, a daily test row, the `wire_layouts` proof that every
     old call keeps its layout (design D1 to D4).
2. **The mod (variant A).** The guard model gets the vanilla villager's UV layout on a 64 x 64 texture: villager
   head, nose, hat, body (6 deep) and robe, legs; humanoid arms at the sides made of the villager's sleeve and a
   hand box from the crossed-arms bar (design D5). Three passes: `entity/villager/villager`,
   `entity/villager/type/<type>` (plains for a type vanilla has no texture for) and
   `armed_villagers:entity/guard/clothing`. The shoulder pads and the quiver show only in the clothing pass.
   All draws (body and armour) go by handle.
3. **Art.** Our placeholder clothing (a tabard, a belt, iron-grey pads), made by a script; a template PNG and a
   layout page so an artist can draw the real one (design D7). The seven copied textures are removed;
   `docs/replace-before-public.md` is emptied.
4. **Measured.** The cost with 20 guards before H1, after H1 with the old look, and after variant A (design D8).

Order: the engine first, measured; then the mod.

The `guard-look` delta of this change modifies four requirements of the change `guard-look`, which is not
archived yet. Archive `guard-look` first, then this change (OpenSpec refuses a MODIFIED delta with no main spec).

## Features of `guard-look`, and what changes for them

| `guard-look` | Here |
|---|---|
| The original's guard geometry on a 128 x 128 texture | the same humanoid shape on the villager's 64 x 64 layout; the body is 6 deep, not 4 (the villager's) |
| Seven merged textures (ARR), one pass | vanilla villager and type textures by name, plus our clothing: three passes |
| Shoulder pads without a chestplate; quiver with a bow | kept; drawn in the clothing pass only |
| Armour, dye, glint, items, poses, hurt tint, sleep, death | kept; two armour numbers follow vanilla's zombie villager (design D5) |
| A type with no texture draws plains | kept |

## Non-goals

- No change to `model_part`, `bake_layer`, `register_layer_definitions` or any other existing call's layout.
- No copy of any vanilla or original texture into this repository.
- No profession or level layer on a guard (open question 4).
- No new pose, no archer poses (change `archers`), no new entity or item.
- No engine change other than H1 here (H2 to H4 stay put off, `L/docs/horizon-fork.md:82-85`).

## Horizon changes

- **H1, made here** (design D1 to D4): kept models. Workaround if it were not made: the JSON calls as now, at about
  three times the present cost with three passes; the owner rejected that (`L/docs/decisions.md`, 2026-12-08).
- A wasm mod that imports the new calls is refused, whole, by an engine without them: linking checks every import
  (`H/crates/horizon-mod-wasm/src/calls.rs:1-5`). So Armed Villagers after this change loads only on our engine
  until upstream takes H1. That is accepted for now: the mod is private and every player of ours gets our engine.
- No other engine change. The three passes on one tree rely on the entity draw keeping coplanar faces in draw
  order; the first draw checks it (design D6, fallback there, no engine change).

## Risks

- **Three coplanar passes.** If the later pass does not win over the earlier on the same faces, the guard
  flickers. `guard-look`'s first version drew two passes on one tree (base and biome texture, before task 6.2
  merged them) and showed the biome layer; the spike checks it again (task 5.3). Fallback in design D6.
- **The budget may still be missed.** H1 removes the JSON, not the wasm calls (about 12 a guard a frame). Design
  D8 says what happens then (open question 5).
- **Upstream may want another shape for H1.** The calls are additive and small; a change of names before the merge
  request costs one more bump of ours.

## Open questions for the owner

1. **Armour numbers.** The villager's body is 6 texels deep, where the guard's armour chest sits now (z ±3), so the
   chestplate would flicker against the body. **Recommended:** take vanilla's zombie villager numbers: the
   chestplate's body and the boots grow 1.1 instead of 1.0, the rest stays (design D5). The armour still looks the
   same.
2. **Robe thickness.** The villager draws its robe 0.5 texels over the body, so it would poke through a
   chestplate. **Recommended:** 0.05, as vanilla's zombie villager: the robe looks the same and stays under armour.
3. **The quiver's place in the clothing texture.** The 64 x 64 layout has no free 20 x 15 area. **Recommended:** put
   it in the hat's area of the clothing texture and hide the hat in the clothing pass only (design D7): the vanilla
   hats and hoods of the type layers stay; our clothing then has no hood of its own. The other choice is to leave
   the quiver out until the archers change.
4. **Profession on a guard.** **Recommended:** no profession or level layer: a guard is a guard, and a farmer's
   straw hat fights with a helmet.
5. **If 20 guards still cost more than 1 ms after H1.** **Recommended:** report the numbers first; if over, draw the
   clothing pass only within 32 blocks (a guard far away shows the vanilla villager skin with armour). No more
   engine work.
6. **When to send H1 upstream.** **Recommended:** after our in-game proof and measurement (task 4), as a merge
   request on `horizon-rust/horizon` with the numbers in its body; Sunrise later, as `L/docs/horizon-fork.md`
   plans.
7. **The same engine bump as archers' ranged goal?** **Recommended:** no waiting: H1 ships alone now; the ranged
   goal (work put off, `L/docs/decisions.md` 2026-12-07) takes its own bump later.
8. **Placeholder art.** **Recommended:** a dark blue tabard on the robe, a brown belt, iron-grey pads, plain
   colours made by the script, until the owner's art (from a tunic skin with a licence that allows use, drawn on our
   template).
