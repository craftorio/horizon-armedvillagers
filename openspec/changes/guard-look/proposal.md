# Guard look: guards look like the guards of the original Guard Villagers

Short names for paths in this change:

- `O/` is the original Java mod, seymourimadeit/guardvillagers (https://github.com/seymourimadeit/guardvillagers),
  branch `26.1.0`, commit `9074a04` (a clone at `/private/tmp/claude-501/gv/orig`). `OJ/` is
  `O/src/main/java/tallestegg/guardvillagers/`, `OT/` is
  `O/src/main/resources/assets/guardvillagers/textures/entity/guard/`.
- `H/` is our Horizon fork `../horizon` at `45808d0` (`HORIZON_COMMIT`). `HV/` is
  `H/crates/horizon-mod-vocab/src/`. `HD/` is `H/docs/modding/src/how-to/`.
- `M/` is this repository. Its `src/` is being changed now by the server work (ratio, config, alerts, healing);
  the `M/src` lines below are those of the working tree on 2026-12-07 and may move.

## Why

A guard today is a plain villager in iron armour with a sword (`M/src/server.rs:97-125`). The villager model has
no armour layer and holds its item in crossed arms, so a player cannot tell a guard from a farmer. The owner wants
the guards to look like the guards of the original Java mod (the owner, 2026-12-07): a humanoid body with a
villager head and nose, arms at the sides, a look for each village biome, and the armour, shield and weapon shown.

The plan was agreed in outline in `../horizon-vanillaworld/PLAN.md:108-110` and researched in
`../craftorio-launcher/docs/mod-api-native-vs-wasm.md:101-114` ("Own look for a vanilla mob"). The mod stays a
WebAssembly mod.

Why it exists (the game design rule): a guard is a fighter of the village. A player must see at a glance who
defends the village, who to protect and who not to hit. Nothing else in the pack gives the villagers a fighter's
look. Overlaps: the vanilla iron golem (another defender, its own look); none of our mods draws villagers.

## What changes

1. **Mark.** The server puts a synced entity attachment on each guard (`armed_villagers:guard_look`), next to the
   tag it uses now (`M/src/rules.rs:49`, set at `M/src/server.rs:244,286`). The attachment carries what the
   client cannot read itself: whether the guard is aggressive and a counter of its sword swings.
2. **Cache.** The client reads, once a tick, the guards it sees, their villager type, their equipment and the
   attachment, into a cache.
3. **Hide.** For a guard, `render_living_pre` hides every part of the villager model, and `render_worn_equipment`
   hides the villager's held item. The shadow, the name tag, the flames and the leash stay.
4. **Draw.** An entity layer on `minecraft:villager` draws, for a guard, our model in vanilla's model frame: the
   original's geometry (`OJ/client/models/GuardModel.java:26-56`) rebuilt in Rust, with the original's textures,
   one per villager type (`OT/guard_variants/`), posed from the render state (walk, head, body turn, death, hurt
   flash, sleep), the arm pose of an item in hand, the weapon raised while aggressive, and a swing.
5. **Armour and items.** The same layer draws the worn armour (the original's armour model,
   `OJ/client/models/GuardArmorModel.java:21-33`, with the armour textures of each piece, dye and glint) and the
   items in hand (sword, shield) with `draw.item`.
6. **Fallbacks** when a step does not work on wasm (design D7): cancel the villager draw and draw all in the pre
   hook; or only armour and a sword drawn over the plain villager.
7. **Cost check.** A spike first, on wasm, before the full model; then a measure of the frame time with many
   guards in view (design D8). (A client config to turn the look off was built, then removed by the owner.)
8. **Art and credits.** The first version copies the original's guard textures (8 files, All Rights Reserved);
   each copied file is listed in a new `M/docs/replace-before-public.md`; the owner redraws them later. The model
   geometry is the original's Java code (MIT), rebuilt in Rust and credited in `M/NOTICE.md`.

## Features of the original, and what is left out

| The original's look (`OJ/client/`) | Here |
|---|---|
| Guard model: body, villager head, nose, hat, arms, legs (`models/GuardModel.java:26-56`) | yes |
| Shoulder pads when no chestplate (`renderer/GuardRenderer.java:105`, `GuardModel.java:62-63`) | yes |
| Quiver when it holds a bow or crossbow (`GuardRenderer.java:96,104`) | yes, shown only with a ranged weapon (archers come later) |
| Biome variant texture, plains when missing (`GuardRenderer.java:187-211`) | yes, from the villager's own type |
| Scale 0.9375 (`GuardRenderer.java:69-72`) | yes |
| Armour layer, inner 0.5 and outer 1.0 (`client/GuardClientEvents.java:45`) | yes |
| Items in hand (`GuardRenderer.java:51`) | yes |
| Weapon raised while aggressive (`GuardModel.java:70-72,105-111`) | yes, through the attachment (the client cannot read it) |
| Attack swing (vanilla `HumanoidModel`) | yes, through the swing counter, may start a tick late |
| Arm poses of a shield block, bow, crossbow (`GuardRenderer.java:120-180`) | shield block and crossbow poses left out: our guards do not block, and archers come in a later change |
| Kick (`GuardModel.java:65-68`, `common/entities/Guard.java:375-391`) | left out: our guards do not kick |
| Eating arm pose (`GuardModel.java:74-103`) | left out: our guards heal by clerics and rest, they do not eat |
| "Guard Steve" player model (`models/GuardSteveModel.java`, `GuardRenderer.java:35-60`) | left out: the owner wants the villager head |
| Spawn egg icon, lang, loot tables | left out: not a part of the look, and not to be copied |

## Non-goals

- No new entity type: a guard stays a `minecraft:villager` (the server side is unchanged but for the attachment).
- No equip menu (later, after the CUI rework, `../horizon-vanillaworld/PLAN.md:111`).
- No archers here: the quiver and the crossbow poses come with the archer change.
- No new look for babies: a baby is never a guard (`M/src/server.rs:228-246`).
- No copy of the original's lang, loot tables or other assets; only the 8 guard textures, for the private first
  version.
- No Horizon change in this change. The changes that would help are listed and put off (design D9).

## Risks

- **Cost on wasm.** A model part tree crosses the wasm boundary as JSON on each draw (`HV/client/model_layers.rs:548-553`,
  `767-777`): about 40 KB a guard a frame with armour (design D8). Many guards in view may cost frame time. The
  spike measures it before the full work.
- **The textures' licence.** `O/LICENSE` puts `src/main/resources/` under "All Rights Reserved" and says "These
  assets may not be used for any ai-directed version ports". The owner decided to use them in the private first
  version and to redraw them before the repository goes public (`../horizon-vanillaworld/PLAN.md:121-123`). This
  change keeps them out of any public build and lists them.
- **Unproved wasm paths.** Hidden parts, entity layers, synced attachments and mod assets in a wasm mod are
  documented, but none of our wasm mods uses them yet. The spike proves each one first (design D6).

## Open questions for the owner

1. **Copy the textures as they are, or merge them?** The original draws a base texture and a biome texture over
   it, two draws (`GuardRenderer.java:182-211`). Merged into one texture per biome, the model is drawn once, at half
   the cost. **Recommended:** copy the 8 files as they are first; merge into 7 files only if the cost check
   (task 6) shows the second draw costs more than 1 ms a frame with 20 guards. The redraw is easier on merged files
   anyway.
2. **Far guards.** If the cost is too high, guards farther than a distance could keep the plain villager look.
   **Recommended:** no distance limit at first; add one (client config, default 32 blocks) only if the cost check
   fails.
3. **A client switch.** Should a player be able to turn the look off (weak computers, or to compare)?
   **Recommended:** yes, a client config `armed_villagers-client.toml` with `[look] enabled = true`.
4. **A sleeping guard.** Guards are villagers and sleep in beds at night. **Recommended:** draw our model lying in
   the bed, as vanilla's model frame gives it for free in a layer (design D3); if that fails, show the plain
   villager while it sleeps.
5. **Name tag and shadow.** The plan hides the villager's parts instead of cancelling its draw, so a named guard
   keeps its name tag and its shadow. **Recommended:** yes, as designed; the cancel path is only a fallback.
6. **The licence note.** The original's asset licence forbids use in AI-directed ports. **Recommended:** keep the
   owner's decision (private use, listed, redrawn before public), and also ask seymourimadeit for permission, as
   for other All Rights Reserved content (`port before permission`).
