# Tasks: guard look

Each task says how it is checked. Game checks run on a wasm build (`make horizon-mods` of craftorio-launcher, or
the one-mod wasm build script there), in a scratch home in `../horizon-work/`, screenshots in
`../horizon-work/screenshots/<NN>-guard-look/`. After each join check `horizon-ctl screen` for `"missing-mods"`.
Steps 1 to 6 are the spike (design D6): stop and report to the owner when one fails, with the fallback it needs
(design D7). `make check` passes after every task.

## 1. Spike S1: one cube in place of each guard

- [x] 1.1 Copy `OT/guard.png` to `assets/armed_villagers/textures/entity/guard/guard.png`. Create
      `docs/replace-before-public.md` with the file (our path, original path, `O/` commit `9074a04`, "redraw").
      Check: the `.hmod` lists the file (`unzip -l`).
- [x] 1.2 `src/look/mod.rs`: `render_living_pre` that, for a `minecraft:villager` whose id is in a test set
      (for now: every villager wearing a chestplate, read in `client_tick_post`), hides `head`, `body`, `arms`,
      `right_leg`, `left_leg` and draws one cube with the sprite `armed_villagers:entity/guard/guard`.
      Check in game: guards are cubes; plain villagers are unchanged; shadow and name tag (name a guard with a name
      tag) stay. Screenshot.
      Done (2026-12-07): the chestplate test set did not work, because a client reads no equipment of another
      entity (`living_equipment` answers None there). So S1 was checked with the attachment of task 2 at once.
      Proven on wasm: the pre hook, `hide_named` of the 5 names, our sprite from `assets/`, the name tag and the
      shadow stay (`100-armed-villagers-look/04-s1-cubes.png`, `05-s1-cubes-name.png`).
- [x] 1.3 `render_worn_equipment` hides the hands and armour slots of the same villagers. Check in game: no sword
      floats in front of the cube.

## 2. Spike S2: the synced attachment

- [x] 2.1 `src/look/mark.rs`: the attachment type `armed_villagers:guard_look` (variant, aggressive, swings;
      codec; sync). Unit test: the codec round-trips; a missing field reads as its default.
- [x] 2.2 Server: set it where the guard tag is set and in the per-tick arm pass, only when it changes
      (`src/server.rs`, design D1). Variant from the merchant's villager type. Check: a unit test of the "write only
      on change" rule; in game, `/data get entity` (or the mod's log line) shows it once, not each tick.
- [x] 2.3 Client: `client_tick_post` fills the cache from the attachment rows; S1 uses the cache, not the
      chestplate rule. Check in game: a guard far away when the player joins is a cube when the player walks up; a
      second client that joins later sees the same.
      Done: a guard is drawn after the player went 600 blocks away and came back (`06-s2-walk-back.png`) and after
      the game was quit there and opened again (`07-s2-rejoin.png`). A second client was not checked (single
      player only). Equipment is not readable on the client: design D7's last fallback applies (the server puts
      the worn items into the attachment), see task 4.1.

## 3. Spike S3: the guard model in a layer

- [x] 3.1 `src/look/model.rs`: the guard mesh of `OJ/client/models/GuardModel.java:26-56`, baked once with
      `bake_root`. Unit test: the part names and the box count; the head box's UVs on a 128 x 128 texture.
- [x] 3.2 `register_entity_layers` on `minecraft:villager`; for a guard the layer calls `model_frame` and draws
      the model with `guard`. The pre hook keeps hiding but stops drawing the cube. Check in game: a standing guard
      in the original's shape; kill one (death tilt right); a guard asleep at night lies in its bed. Screenshots.
      Done: 08-s3-model, 11-s3-death (tilt right, but not red: task 7.4), 12/13-s3-sleep (in the bed).
- [x] 3.3 Compare the size with a plain villager beside it (the 0.9375 scale, design D4). Check: screenshot side by
      side; fix the scale if the guard is too small or too big.
      Done: `model_frame` leaves out the villager's 0.9375 scale; the guard was 7% too tall (14-s3-size). Scaled
      about the feet in `draw.rs`; 17-s3-size shows the same height.

## 4. Spike S4: armour and items

- [x] 4.1 `src/look/armour.rs`: the armour meshes of `OJ/client/models/GuardArmorModel.java:21-33` (0.5 and 1.0),
      the parts by slot, the texture from `equippable` `asset_id`, dye and foil worked out in the cache. Unit tests:
      the texture path of iron, leather and a mod's asset id; which parts each slot shows.
      Note: the game's atlas names vanilla's armour sprites without `minecraft:` (`entity/equipment/humanoid/iron`).
      The client cannot read a guard's equipment, so the server puts asset, dye, glint and the held stacks into
      the mark (design D7's fallback, `worn.rs`).
- [x] 4.2 Draw the armour in the layer, poses copied from the body; glint for foil. Check in game: iron armour on
      every guard; give one an enchanted helmet (`/item replace entity`) and a dyed leather chestplate.
- [x] 4.3 Items in hand at the arms with `draw.item` (design D5). Check in game: the sword in the right hand, the
      shield in the left of every second guard, both the right way round.
      Done: 16-s4-armour (iron, an enchanted helmet with glint, red leather, swords, a shield, a crossbow).

## 5. Copy the textures and draw the biome look

- [x] 5.1 Copy `OT/guard_variants/guard_<type>.png` for the 7 types to `assets/.../guard/<type>.png`; add each to
      `docs/replace-before-public.md`. Check: the list has 8 files, each in the `.hmod`.
      Done: `unzip -l` of the `.hmod` lists all 8.
- [x] 5.2 Draw the biome texture over the base (a second pass; later merged into one texture, design D8 point 2), `plains` for an unknown type. Unit test: the type
      to sprite mapping. Check in game: guards in a plains, desert, snowy, taiga and savanna village (`/locate`),
      screenshots.
      Done: the 7 types set on summoned guards (`VillagerData`) instead of 5 villages: 18-s5-biomes (in armour),
      19-s5-biomes-bare (no armour: each type's colours). Real villages are checked in task 8.

## 6. Spike S5: the cost

- [x] 6.1 The client config `armed_villagers-client.toml`, `[look] enabled = true` (design D11). Check: off, the
      guards are plain villagers.
      Done, then removed: off drew plain villagers (20-s6-look-off). The owner then removed the setting
      (2026-12-08): guards always use the look; design D11 and the spec scenario are dropped.
- [ ] 6.2 A script in the scratchpad builds a test world with 0, 10, 20 and 40 guards in view (summoned villagers
      that the mod makes guards). Record the frame time on the F3 screen with the look on and off, and with 100
      cows in view and no guards (the cost of the hooks alone). Check: a table in the report; the look adds at most
      1 ms a frame with 20 guards (design D8). If not, apply D8's points 1 to 3 and measure again, then ask the
      owner (open questions 1 and 2).
      FAILED (2026-12-08, offscreen client 960x540, this Mac; `horizon-ctl bench 10`, render thread "prepare"
      phase, 3 runs each). 20 plain villagers (look off): about 3 ms. 20 guards, look on, first version: about 31
      ms (+28 ms). After D8 points 1 and 2 (one merged texture pass; the body tree without hidden pads and quiver):
      about 17 to 20 ms (+15 ms, about 0.8 ms a guard). 0 guards: 1.5 to 2 ms either way; 100 cows cost the same
      with the look on and off (the hooks alone are cheap). Point 3 does not help: the tree's numbers are short
      already. Point 4 (distance) does not help 20 guards near. The cost is the JSON of `ModelPart` on each
      `model_part` call (body about 19 KB, 14 KB after point 1; armour trees 3 to 5 KB each). 40 guards were not
      reached: the mod made only 20 guards of 180 summoned villagers. Left open for the owner: a Horizon change
      (D9 H1), or a mod-side redraw with `cube` calls, or accept the cost.

## 7. The pose

- [x] 7.1 `src/look/pose.rs`: head, walk, idle sway, item arm pose (design D4), as a pure function. Unit tests:
      standing still gives the rest pose; the legs swing opposite; the head follows `y_rot` and `x_rot`.
- [x] 7.2 Aggressive raised arm, from the attachment. Unit test. Check in game: a guard chasing a zombie holds its
      sword high.
      Done: unit test; 22-s7-fight-raised and 23-s8-vanilla-looks show a guard fighting with its sword high.
- [ ] 7.3 The swing: the server counts the hits of a guard (`src/server/alert.rs`, design D1); the client starts a
      6-tick swing when the count changes. Unit test: the swing's progress from the tick; no swing on the first
      sight of a guard. Check in game: the guard swings at each hit (a short video or two screenshots).
      Unit tests done. In game not shown: screenshots are about a second apart, too slow to catch a 6-tick
      swing (22-s7-fight-sheet). Needs a video or a person watching.
- [x] 7.4 Hurt flash: if the layer's draw is not red when hurt, tint it from `has_red_overlay`. Check in game: hit a
      guard.
      Done: the layer gets no red overlay (11-s3-death); the body is tinted 0xFF8080 while `has_red_overlay`
      (armour and items not, as in vanilla). 19-s7-hurt.
- [x] 7.5 Shoulder pads without a chestplate, the quiver with a bow or crossbow. Unit test of the rules. Check in
      game: take one guard's chestplate off (`/item replace entity ... with air`).
      Done: unit test of the rule; the pads show on bare guards (19-s5-biomes-bare). No guard holds a bow now
      (archers are a separate mod), so the quiver was not seen in game. The body is baked in four forms
      without the hidden parts (design D8 point 1).

## 8. Finish

- [x] 8.1 `NOTICE.md`: credit seymourimadeit's Guard Villagers (MIT code: the model geometry and poses) and the
      textures (All Rights Reserved, private, to be redrawn), design D10.
- [x] 8.2 `README.md`: a "Look" section (what is drawn, the copied art and its list).
- [ ] 8.3 A last game check: a village by day and by night, a fight with zombies, a named guard, a guard on a
      lead. Screenshots in one folder.
      Not done: the cost check failed first (6.2); left for after the owner's answer.
- [x] 8.4 Plain villagers, a zombie villager and a wandering trader look as in vanilla. Check in game.
      Done: 23-s8-vanilla-looks (a farmer, a zombie villager, a wandering trader as in vanilla).
- [ ] 8.5 Report the frame time numbers, the fallbacks used (if any) and the Horizon changes that would help.

## 9. Records (main session, outside this repository)

- [ ] 9.1 Record H1 to H4 (design D9) as put off in `../craftorio-launcher/docs/horizon-fork.md`, and the
      owner's answers in `../craftorio-launcher/docs/decisions.md`.
- [ ] 9.2 Update `../craftorio-launcher/docs/mod-api-native-vs-wasm.md` ("Own look for a vanilla mob") with what
      the spike proved on wasm.
