# Tasks: archers

Short names as in `proposal.md` (`H/`, `HC/`, `HV/`, `M/`, `A/`, `L/`, `S/`); "design Dn" is `design.md`.
Each task says how it is checked. The engine tasks (1-3) are for an Opus coder, in a worktree
`../horizon-work/horizon-ranged-goal` of `../horizon` (never in `../horizon` itself), one commit at the end. Engine
checks: `cargo fmt`, `cargo clippy -p horizon-client -p horizon-mod-vocab --all-targets -- -D warnings`, the tests
named below. Mod repositories: `make check` after every task; new files at most 400 lines. Long shell work goes
into a script in the scratchpad's `archers/` folder. Game checks run in a scratch home in `../horizon-work/`,
screenshots in `../horizon-work/screenshots/<NN>-archers/`; after each join check `horizon-ctl screen` for
`"missing-mods"` (fix it with the same build on both sides or a fresh world, never wait). Stop the game and the
server at the end.

## 1. Engine: the call and the goals

- [ ] 1.1 Before any change, at `45808d0`: `cargo run -q -p horizon-mod-api --example wire_layouts >
      scratchpad/archers/before.json`. Check: the file has `count` and `core`.
- [ ] 1.2 `HV/entity/ranged_goal.rs` (new): `RangedGoal { Bow { speed, interval, radius, friends },
      Crossbow { speed, radius, friends } }`, `#[non_exhaustive]`, `Wire`, doc comments in the style of `GoalSpec`;
      `RangedGoal::id()`. Export it as `GoalSpec` is exported. Check: `cargo check -p horizon-mod-api`; a unit test
      of `id()`.
- [ ] 1.3 `HV/host/mobs.rs`: `mob_add_ranged_goal(&mut self, mob, priority, goal: &RangedGoal) -> bool` beside
      `mob_add_goal`, "Side: server", the refusals of design D1 in its doc. Check: the generated
      `MobRef::add_ranged_goal` exists (`cargo doc -p horizon-mod-api` or a compile test).
- [ ] 1.4 `HC/mobs/ranged_friends.rs` (new): `Friends`, `line_blocked` (design D3). Unit tests: a villager on the
      line blocks; one a block beside it does not; the target itself does not; a friend behind the target does
      not; the player blocks only with `players` set and only when it is not the target; a dead or removed mob
      does not.
- [ ] 1.5 `HC/mobs/illager.rs`: `CrossbowAttack` gets `friends: Option<Arc<Friends>>` and a "touch the charging
      flag" field (design D4); a `pub(crate)` constructor for the call; in `Ready`, a blocked line holds the shot
      and strafes (design D3). `crossbow_goal` and the pillager keep `None` and the flag. Check: existing pillager
      and piglin tests pass unchanged; a new test: a charged goal with a villager on the line sends no
      `CrossbowShot`, and sends one after the villager moves away.
- [ ] 1.6 `HC/mobs/undead.rs`: `BowAttack` gets `friends` and a shot sound field (design D4); a full pull on a
      blocked line keeps drawing and strafes. Skeletons keep `None` and `entity.skeleton.shoot`. Check: existing
      skeleton tests pass; a new test as in 1.5 with `BowShot`; the goal from the call plays `entity.arrow.shoot`.
- [ ] 1.7 `HC/game/modding/native_mob_ranged_goal.rs` (new): `Game::mob_add_ranged_goal`, the checks of design
      D1, `species_list` shared from `native_mob_goals.rs`; `goal_id` gets `ranged_crossbow_attack` and
      `ranged_bow_attack`. Tests (`#[ignore = "daily"]`, prepared resources, as the other goal tests of
      `native_mob_goals.rs`): a villager gets each kind and `goals()` lists its id; `remove_goal` by that id removes
      it; a bat, a stale handle, a negative radius, a NaN speed, a negative interval, an empty and an unknown
      species list are refused; a pillager's own goal reads as `ranged_crossbow_attack`.
- [ ] 1.8 A daily test row file `tools/ci/ignored-tests/daily-horizon-client-mob-ranged-goal.txt` with the exact
      test names of 1.7, in the format of `daily-horizon-client-mob-reset-goals.txt`. Check:
      `python3 tools/ci/check_ignored_test_rows.py` passes.
- [ ] 1.9 Docs: `HV/hooks/notes.rs`, section "Mob AI goals" (after `:1010`): a paragraph on `add_ranged_goal`, the
      two ids, friends and their limits (a straight line, one player), and that a pillager's goal now reads as
      `ranged_crossbow_attack`. `docs/modding/src/concepts/parts/entity-parts-and-mob-goals.md`: a short example
      (a villager with a crossbow and the goal). Check: `mdbook build docs/modding` if the tree builds it; no
      broken links.

## 2. Engine: proof and commit

- [ ] 2.1 `wire_layouts` again into `after.json`; `diff` as design D2: only `count` + 1 and one new key for
      `mob_add_ranged_goal`; `core` the same. Put the diff in the report. Also run `tools/ci/surface_report.py` if
      it runs locally.
- [ ] 2.2 The engine's checks: the new tests, `cargo test -p horizon-client --lib mobs::` and the daily tests of
      1.7 with `--ignored` (prepared resources as the repository's docs say), clippy, fmt. Check: all pass.
- [ ] 2.3 In game, on the new engine: the base mod `armed_villagers.hmod` built at `45808d0` (the file, not
      rebuilt) loads and its guards fight. Check: `horizon-ctl screen` is `playing`; the log has no refusal.
- [ ] 2.4 One commit "feature(mods): mob_add_ranged_goal, a ranged attack goal with a friendly-fire check" in the
      worktree, pushed to our fork's `main` by the main session. The same task adds the row to "In the fork, to
      send upstream" of `L/docs/horizon-fork.md` and a line to `L/docs/decisions.md`.

## 3. Engine: wasm and native

- [ ] 3.1 A wasm guest that imports only `mob_add_ranged_goal` loads on the new engine and is refused on
      `45808d0` with a missing-call refusal (a runtime test in `H/crates/horizon-mod-wasm/src/runtime_tests/`
      with `calls::answering`, or the check in game of 5.1 and 5.2). Check: the test passes, or the game logs.
- [ ] 3.2 A native mod can call it: `horizon-nativetest` (or a test in `native_mob_ranged_goal.rs` through the
      `MobRef` handle) adds the goal. Check: a passing test.

## 4. The archers mod (new repository)

- [ ] 4.1 Create `craftorio/horizon-armedvillagers-archers` (private) and the checkout
      `../horizon-armedvillagers-archers` with the layout of design D7, `HORIZON_COMMIT` = the engine commit of 2.4,
      `horizon-mod.toml` (id `armed_villagers_archers`, `side = "server"`, GPL-3.0-only, no dependencies).
      Add it to `REPOS` of `L/scripts/agents-sync.sh` (main session). Check: `make check` passes on an empty mod.
- [ ] 4.2 `src/config.rs` and `examples/armed_villagers_archers.toml`: the keys of design D7, a bad file keeps the
      old settings (as `M/src/config.rs`). Unit tests: defaults, a missing key, a bad value, shares clamped to
      0..=1, radii and speed clamped above 0.
- [ ] 4.3 `src/rules.rs`: `pick` (design D7, step 2) and the weapon choice, pure. Unit tests: 3 guards and share
      0.34 give 1 archer, 1 guard gives none, 6 give 2; no-shield guards first; lowest id next; a lower share sends
      the newest archers back; a guard with no village key waits; `bow_share` 0, 0.5 and 1.
- [ ] 4.4 `src/server.rs`: the sweep every 20 level ticks, arming and un-arming (design D7, steps 1-4), each step
      read back first. Unit test of the "what is missing" rule, as `M/src/rules.rs:99-105`.
- [ ] 4.5 `entity_join_level`: when a guard with the archer tag comes back with its chunk, add the ranged goal at
      once, if the hook's host can (else the sweep does it within a second; write down which). Check in game:
      leave and come back to a village; the archers shoot at once or within a second.
- [ ] 4.6 `projectile_impact` and `hears_projectile_impacts` (design D5), the static archer set. Unit test of the
      "pass or not" rule (owner, kind, the set, `pass_through`).
- [ ] 4.7 `README.md` (what it does, config, works only with Armed Villagers and our engine, what happens without
      either) and `NOTICE.md` (ideas from seymourimadeit's Guard Villagers, MIT; no code or assets copied).

## 5. Checks in game (archers mod with the plain villager look)

- [ ] 5.1 Both mods, the new engine, a village with 6 or more villagers: a third of the guards hold crossbows.
      Night: they shoot zombies from afar; swordsmen fight in melee. Screenshot.
- [ ] 5.2 A villager steps between an archer and a zombie: the archer does not shoot, steps aside, and shoots
      when the line is clear. Screenshot or a log line of the held shot (a debug log of the test build only).
- [ ] 5.3 A stray arrow: an archer shoots past a villager or a golem (spread at hard difficulty); the arrow
      passes through; no guard turns on the archer (the base mod's alert stays quiet).
- [ ] 5.4 Save, quit and load: each archer has one ranged goal (`goals()` count in a debug log), its crossbow, no
      shield, and keeps shooting.
- [ ] 5.5 `bow_share = 1.0`: archers get bows and shoot with the bow sound. Back to 0: the next new archers get
      crossbows (old ones keep their bows).
- [ ] 5.6 Each mod alone: the base mod without the archers mod has only swordsmen and no errors; the archers mod
      without the base mod logs nothing bad and does nothing.
- [ ] 5.7 The archers mod on an engine without the call (`45808d0`): only it is refused, with a message that
      names the call; the base mod runs.

## 6. The base mod (`M/`)

- [ ] 6.1 `src/rules.rs`, `src/server.rs`: a guard holding a bow or a crossbow gets no shield. Unit test.
- [ ] 6.2 Drop the dead archer stub: `ranged_goal_available`, `Role::Archer`, the crossbow item key, the two
      archer tests (`M/src/rules/tests.rs:140,158`); README's "No archers" points to the archers mod. Check:
      `make check`.
      Note (2026-12-08): already gone, removed in the legacy cleanup after `guard-look`. `rules::off_hand(id)`
      now gives the shield; README says "Swordsmen only".
- [ ] 6.3 After `guard-look` tasks 1-5: the attachment's `ranged` field (design D6) with default 0, written only
      on change. Unit tests: the codec reads an old value without the field as 0; the state rule (none, bow
      draw, crossbow charge, charged) from the server reads.
- [ ] 6.4 `src/look/pose.rs`: the bow draw, crossbow charge and crossbow hold arm poses, and the quiver with a
      ranged weapon in hand. Unit tests of the pose numbers. Check in game: an archer draws, charges and aims;
      screenshots of each.

## 7. Rollout (main session)

- [ ] 7.1 The owner answers question 6 (other rows in the bump); those rows are made as their own commits first.
- [ ] 7.2 `make horizon-bump COMMIT=<sha>`; `S/mods.toml` (branch `armed-villagers`) gets the `[[wasm]]` entry of
      design D8; `make horizon-release`. Check: the release's compare lists `armed_villagers_archers` as a server
      wasm mod; a player joins the server without the archers mod installed.
- [ ] 7.3 Record in `L/docs/decisions.md` and `../horizon-vanillaworld/PLAN.md` that archers shipped.
