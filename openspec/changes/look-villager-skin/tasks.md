# Tasks: look variant A and kept models

Short names as in `proposal.md`; "design Dn" is `design.md`. Each task says how it is checked.

Engine tasks (1-4) are for an Opus coder in a worktree `../horizon-work/horizon-kept-models` of `../horizon` (never
in `../horizon` itself), one commit at the end. Engine checks: `cargo fmt`, `cargo clippy -p horizon-client
-p horizon-mod-vocab -p horizon-mod-api --all-targets -- -D warnings`, the tests named below. New engine files at
most 400 lines. Mod tasks (5-8): `make check` after every task. Long shell work goes into a script in the
scratchpad's `look-villager-skin/` folder. Game checks run in a scratch home in `../horizon-work/`, screenshots in
`../horizon-work/screenshots/<NN>-look-villager-skin/`; after each join check `horizon-ctl screen` for
`"missing-mods"` (fix it with the same build on both sides or a fresh world, never wait). Stop the game and the
server at the end. Never touch the dev server.

## 1. Engine: the calls

- [x] 1.1 Before any change, at `45808d0`: `cargo run -q -p horizon-mod-api --example wire_layouts >
      scratchpad/look-villager-skin/before.json`. Check: the file has `count` and `core`.
- [x] 1.2 `HV/client/kept_models.rs` (new): `KeptModel`, `PartOverride`, `KeptModelError`, the four limits
      (design D1), `Wire`, `#[non_exhaustive]`, constructors, doc comments in the style of `model_layers.rs`.
      Export them as the `model_layers` types are. Check: `cargo check -p horizon-mod-api`.
      Done: with a seventh error `Unavailable` for a host that does not draw (`NoBackend` needs one; design D1).
- [x] 1.3 `ModelPart::part_index(path)` in `HV/client/model_layers.rs` (design D1). Unit tests: the root is 0; a
      tree `a(b, c(d))` gives `a` 1, `a/b` 2, `a/c` 3, `a/c/d` 4 (depth first, in `children()` order); an unknown
      path is `None`; an empty path is the root.
- [x] 1.4 `HV/host/draw.rs`: `keep_model` and `free_model` on `DrawClientHost`, `kept_model` on
      `BlockEntityDrawContext`, with the doc comments of design D1 (meaning, refusals, lifetime, the note that an
      engine without them refuses a wasm mod that imports them). Run the generator as `H/AGENTS.md` says. Check:
      `cargo check -p horizon-mod-api -p horizon-client`; `python3 tools/ci/check_api_boundary.py` passes.
      Done: `check_api_boundary.py` gives 0 findings when given `--generated-root` (cargo's new build-dir layout hides the generated files from its default search; not ours).

## 2. Engine: the store and the draw

- [x] 2.1 `HC/game/modding/kept_models.rs` (new): the store (design D2): keep (replace keeps the handle), free,
      the owner and namespace check, the limits, the flat form. Unit tests: keep and replace answer the same
      handle; a freed handle is unknown and never comes back; `NotOwned` for another mod's namespace, for
      `minecraft:` and with no owner; `TooManyParts`, `TooManyPolygons`, `OverBudget` at each limit + 1, with
      nothing kept; `NotFinite` for a NaN in a pose or a vertex.
- [x] 2.2 The `kept_models` field on `Game` beside `dynamic_textures` (`HC/game.rs:1581-1583`), and
      `HC/game/modding/native_kept_models.rs` (new): `keep_model` and `free_model` with the owner from
      `current_native_mod()`. Check: `cargo check -p horizon-client`.
- [x] 2.3 The kept draw beside `draw_model_part` (design D3), and `GameBlockEntityDrawContext::kept_model`
      (`HC/game/host/draw.rs`). `draw_model_part` and `part_transform` are not changed. Unit tests: with no
      overrides the vertices equal `draw_model_part`'s of the same tree exactly; with overrides they equal those
      of a copy posed with `load_pose`; `visible: false` hides a part and its children; glint marks the kept
      draw's quads as it does `model_part`'s; false and no vertices for an unknown handle, an unknown sprite, an
      index out of range, a NaN pose, too many overrides.
- [x] 2.4 A daily test (`#[ignore = "daily"]`): a kept tree draws the same vertices before and after a resource
      reload (as `a_registered_layer_bakes_and_draws_before_and_after_a_reload`). Its exact name in a new file
      `tools/ci/ignored-tests/daily-horizon-client-kept-models.txt`, in the format of
      `daily-horizon-client-gui-entity-own-player.txt`. Check: the test passes with `--ignored` and prepared
      resources; `python3 tools/ci/check_ignored_test_rows.py` passes.
      Done: passes with `HORIZON_TEST_RESOURCES` (55 s). `check_ignored_test_rows.py` still reports `native_level_world.rs:567`, from engine commit 0fcba82, not this change.
- [x] 2.5 A wire loopback test beside `wire_loopback/entity_layers.rs`: a guest keeps a two-part tree and draws it
      with one override; the host sees the same tree and the override. Check: the test passes.
- [x] 2.6 The measure test of design D8 (ignored, prints the times). Check: it runs; note the two numbers.
      Done: 1000 draws of a 13-box tree: `model_part` 143.6 ms, `kept_model` 0.32 ms (release; debug 1.40 s and 7.8 ms).

## 3. Engine: proof, docs and commit

- [x] 3.1 `wire_layouts` again into `after.json`; `diff` as design D4: only `count` + 3 and three new keys; `core`
      the same. Put the diff in the report. Also `tools/ci/surface_report.py` if it runs locally.
      Done: `count` 2556 to 2559 and the keys `BlockEntityDrawContext::kept_model`, `ClientHost::free_model`, `ClientHost::keep_model`; `core` the same.
- [x] 3.2 Docs (design D4): the notes in `HV/hooks/register_layer_definitions.rs`, the section "Models the game
      keeps" in `HD/how-to/client/model-drawing.md` with a compiled example, a pointer in
      `HD/how-to/client/entity-layers.md`. Check: `mdbook build docs/modding` if the tree builds it; no broken links.
- [x] 3.3 All engine checks of the header, the new tests, `cargo test -p horizon-client --lib modding::`.
- [x] 3.4 One commit "feature(mods): kept models, a model part tree the game keeps and draws by handle" in the
      worktree. The main session pushes it to our fork's `main`, moves H1 in `L/docs/horizon-fork.md` from "Needed,
      put off" to "In the fork, to send upstream", and writes a line in `L/docs/decisions.md`.
      Done: branch `kept-models` of the fork (GitHub), commit `b9710342e16`, pushed as a branch only.

## 4. Engine in game, measured (before the look changes)

- [x] 4.1 A client and a server on the new engine with today's `armed_villagers.hmod` built at `45808d0` (the file,
      not rebuilt): it loads, guards look as before. Run E0 (on `45808d0`) and E1 (design D8). Check:
      `horizon-ctl screen` is `playing`; E1 equals E0 within the noise; numbers in the report.
      Done: E0 and E1 the same (guards prepare about 28-31 ms, plain about 3 ms). A release build of the worktree needs `cargo-horizon-mod wasm-std target/release/horizon-wasm-std.wasm` beside the game, else every wasm mod is refused; the file is the same bytes as on `45808d0`.
- [x] 4.2 `M/HORIZON_COMMIT` = the new engine commit. `M/src/look/kept.rs` (design D9): keep today's body tree in
      one form (pads and quiver in it, hidden per draw by override) and the four armour trees in
      `client_tick_post`; the override list from `Poses` (pure, unit tested:
      indices from `part_index`, one entry for each posed part); on a refusal, one log line and `model_part`.
      Check: `make check`.
      Done: `make check` runs against the worktree's API (a copy of the mod with the path changed) until the main session bumps `../horizon`; `../horizon` is still at `45808d0`.
- [x] 4.3 `draw.rs` and `armour.rs` draw by handle; the look is unchanged (same textures, one pass). Check in game:
      the same scene as `guard-look`'s screenshots (`19-s5-biomes-bare`), side by side; run E2. The owner sees E0,
      E1, E2 before task 5.
      Done: E2: guards prepare about 5.5-7.2 ms, plain about 2.4-3.5 ms. The look is the old one (`02-E2-look.png`); the exact `19-s5` scene could not be repeated (the mod puts armour back and adds its own guards). The coder went on to task 5 without waiting for the owner, as the brief says; the owner sees E0 to E3 together.

## 5. The mod: variant A geometry and passes

- [x] 5.1 `model.rs`: the tree of design D5, texture 64 x 64, one form (pads and quiver are parts, hidden per
      draw). Unit tests: the part names and parents; each box's net as the D5 table (min and max UV in texels, as
      `the_head_box_lies_on_its_texture_place`, `M/src/look/model.rs:152-170`); the hand box lies in 44..60 x
      38..46; the left arm and leg are mirrored.
- [x] 5.2 `armour.rs`: chest body and boots grow 1.1 (design D5, question 1). Unit test: the chestplate body's
      depth is more than the robe's, the robe's more than the body's.
- [x] 5.3 The three passes of design D6 with the hidden parts per pass; `variant_sprite` becomes
      `entity/villager/type/<type>` with plains for others. Unit tests of the sprite rule and of the visibility
      per pass (pads only in pass 3 and only without a chestplate; quiver only in pass 3 with a bow or crossbow;
      hat hidden in pass 3). Check in game, first: a plains guard up close and turning, no flicker between the
      passes (else the fallback of D6, and say so). Screenshot.
      Done: screenshots `102-armed-villagers-skin/21-close-front.png`, `22-close-back.png`, `24-uniform-*.png`: the clothing shows over the robe and the robe over the skin, no flicker seen. The first try showed no clothing: the game's sprite cache (`game/.horizon-cache/resourcepacks/horizon-sprites.cache`) kept the old mod's sprites; it must be cleared when a mod's textures change.
- [x] 5.5 The owner's look review (design, "Changes after the owner's look review"): no robe, pads painted in grey
  iron, the coat after the owner's references, biome tints instead of village colours, heads (face and hair). Unit
  tests: model parts, the outer layer, armour depth, coat per type with its file, head art and tags. Check in game:
  one guard at the reference's angles, `screenshots/104-armed-villagers-one-guard/` (with the comparisons).
  Done: the owner approved the one guard ("looks good, keep it as is", 2026-12-08). Then, at the owner's word: the
  hair only on the hat; the coat in the robe colour of each vanilla type; the patch over the eye
  (`106-armed-villagers-eye-patch/`). Shaders off and BSL: `105-armed-villagers-final/` (no flicker of the passes;
  the hurt tint shows; armour covers the outer layer).
- [x] 5.4 Check in game: one guard of each of the seven types (summon villagers with `VillagerData` type, let the
      mod make them guards) shows the vanilla skin and robe of its type; a guard of a mod's type shows plains;
      hoods (snow, desert) show. Screenshots.
      Done: `105-armed-villagers-final/{off,bsl}-types-row.png`: seven coats, the type's headwear (snow, desert,
      swamp, jungle, savanna) shows over the head and hair. Not in game: a mod's type (no such mod at hand); the
      plains fallback is a unit test (`clothing_sprite`).

## 6. The mod: art

- [x] 6.1 `src/look/art.rs` (named so in the code) and the `png` dev-dependency (design D7). Unit tests: every face of every box gets
      its part's colour and nothing else is painted; no two parts' faces overlap on the texture except the two
      pads (shared) and the arms and legs (mirrored, shared).
      Done: the code is `src/look/art.rs` (with `art_tests.rs`), built only for the tests.
- [x] 6.2 `make clothing-art` writes `docs/art/clothing-template.png` and the placeholder
      `assets/armed_villagers/textures/entity/guard/clothing.png`. Check: both files exist and are 64 x 64; the
      placeholder shows in game (tabard, belt, pads).
      Done: one texture for each uniform colour, `clothing_<colour>.png` (blue, red, green, brown, black), not one `clothing.png` (design D7, the owner's colour wish); copper shoulder pads (the owner, 2026-12-08).
- [x] 6.3 `docs/clothing-layout.md`: the list of design D7, the template, how to rebuild it, and that vanilla
      textures are drawn by name, so the art must not repeat the villager skin.
- [x] 6.4 Remove `assets/armed_villagers/textures/entity/guard/{desert,jungle,plains,savanna,snow,swamp,taiga}.png`;
      `docs/replace-before-public.md` keeps its title and says the list is empty (no copied art). Check:
      `git ls-files assets` lists only `clothing.png` under `entity/guard/`; the package builds.
      Done: the folder holds the five `clothing_<colour>.png`.
- [x] 6.5 `NOTICE.md`: the original's textures are gone; the model numbers of head, robe, arms and armour follow
      vanilla's villager and zombie villager models, read from the game's model data; vanilla textures are drawn
      by name, not shipped. `README.md` "Look": three passes, the clothing art, the engine it needs.

## 7. Checks in game and measure

- [x] 7.1 Armour on a guard: iron set, leather dyed, an enchanted piece; no flicker of chestplate and robe; pads
      without a chestplate. Screenshots.
      Done: `25-leather-glint-bow.png`: iron pieces, a dyed and enchanted leather chestplate (pads hidden under it), a bow. Not checked: the quiver from behind, the glint up close.
- [ ] 7.2 Poses as `guard-look`: walk, raised sword when aggressive, hurt tint on all three passes, death, a guard
      asleep in a bed, a named guard, a guard on a lead. Screenshots.
      So far: the hurt tint (`105-armed-villagers-final/*-hurt.png`, with the knockback walk swing), guards asleep in
      beds (`103-armed-villagers-readme/06b-night-bed.png`), the dusk fight (`05*`). Not checked: death, a named
      guard, a guard on a lead.
- [ ] 7.3 Plain villagers, a zombie villager and a wandering trader look as in vanilla.
- [x] 7.4 Run E3 (design D8). Check: a table E0 to E3 in the report; the look adds at most 1 ms with 20 guards
      over 20 plain villagers. If not, stop and ask the owner (question 5).
      Done: E3 adds about +3.0 ms (guards 5.1-5.9 ms, plain 2.0-3.2 ms), over the budget. Reported to the owner first, then the 32-block rule for the clothing pass is in (`cache::NEAR`); it does not change a scene within 32 blocks. Diagnostic builds: the layer that returns at once costs about +1.3 ms, body passes without armour and items about +2.4 ms; vanilla armour stands with the same kit cost the same as bare ones. So about 1.3 ms is the fixed cost of a wasm layer call for each guard, which the mod cannot remove.
- [ ] 7.5 The mod on `45808d0`: refused with a message that names a missing call. Check: the game log.

## 8. Records and rollout (main session)

- [ ] 8.1 `L/docs/decisions.md`: the owner's answers; `L/docs/mod-api-native-vs-wasm.md` "Own look for a vanilla
      mob": the cost after H1.
- [ ] 8.2 `make horizon-bump COMMIT=<sha>` and a full release with the new engine before the mod ships.
- [ ] 8.3 Upstream (question 6): the H1 commit re-applied on `gitlab/main`, the same checks, a draft merge request
      from `gitlab-craftorio` with the E0 to E3 numbers; `L/docs/horizon-fork.md` gets its link.

## 9. Code swap (the owner, 2026-12-08): no code of seymourimadeit's Guard Villagers

See the design's last section.

- [x] 9.1 Armour by vanilla's zombie villager layers (`bake_layer`), kept by handle; the chestplate's body drawn
      deeper over the coat. Check: iron, dyed leather with a glint on a guard in game
      (`170-armed-villagers-armour-swap/`). Not done: the trim (the API has no read of a piece's trim for a custom draw).
- [x] 9.2 The weapon pose of our own (low, ready, swing) with pure tests; a guard with no AI is calm. Check: unit
      tests; the guards in `171-armed-villagers-readme-retake/` hold their swords low.
- [x] 9.3 No quiver and no pad parts or code. `NOTICE.md`: the Guard Villagers of seymourimadeit is the source of the
      ideas only; its MIT text is no longer carried.
- [x] 9.4 The cost against E4 (+3.55 ms for 20 guards): measured once after the swap, +3.81 ms (guards 6.82 ms, plain 3.01 ms, median of 6 benches, a busy machine; raw numbers in `170-armed-villagers-armour-swap/raw-E5-bench.txt`). See the report and `docs/decisions.md` of
      craftorio-launcher.

## 10. Bug fixes of 2026-12-08 (design D10)

- [x] 10.1 A guard stays in the client cache while its mark exists; the tick reads the marks of the guards a frame drew
      and of the guards the cache does not have yet. Check: a guard teleported in front of the camera showed the
      vanilla look on 14 of 29 frames before, on none after (`172-armed-villagers-sleep-fix/T1-*.png`, `T2-*.png`);
      a guard re-equipped in view kept its look on 30 of 30 frames (`T3-*.png`). The cost: +2.66 ms for 20 guards
      (guards 6.11 ms, plain 3.46 ms, median of 6 benches; the run before measured +3.81 ms).
- [x] 10.2 A sleeping guard is posed at rest and its sword and shield are not drawn. Check: pure tests; a guard and a
      plain villager in beds facing north, south, east and west (`after-*.png`).
- [ ] 10.3 Open: the guard that lay on the floor beside its bed in the README shot of the 171 folder was not seen
      again; guards and villagers lie in their beds in the four directions. Not explained.

## 11. Bug fixes of 2026-12-09

- [x] 11.1 The helmet flickered with the top of the head (the owner, dev server): it sat one texel low on our head
      pivot (design, "Helmet on our head pivot"). `armour::fit_helmet` puts it where vanilla has it; unit tests check
      that each armour layer lies at least 0.15 texel outside the one under it. Check: BSL shots of leather, chainmail
      and iron, both faces, all seven types, close and at 10 blocks, before and after
      (`176-armed-villagers-helmet/`).
