# Tasks: guard eating

`make check` passes after every task. Game checks run on a wasm build in a scratch home in `../horizon-work/`,
screenshots in `../horizon-work/screenshots/181-armed-villagers-eating/`; after each join check `horizon-ctl screen`
for `"missing-mods"`.

## 1. The meal on the mark

- [x] 1.1 `src/look/mark.rs`: `GuardLook.eat` (none, eating, stopped), coded as the byte `Eat`; a missing field reads
      as none. Check: the codec test keeps it.
- [x] 1.2 `src/server/eat.rs`: the meal state of each guard; `mark::update` writes it. Check: unit test of the state.

## 2. The pose

- [x] 2.1 `src/look/pose.rs`: `Frame.eat` (weight) and `Frame.eat_ticks`; the eating arm (horn angles), the bob every
      4 ticks until 80% of the meal, the head's small nod. Check: unit tests of the angles and the bob.
- [x] 2.2 `src/look/cache.rs`: the meal starts on the first frame after the tick saw it, blends in and out, and ends
      at once when stopped. Check: unit tests of the timing.
- [x] 2.3 `src/look/draw.rs`: the bread is drawn in the raised hand; the shield stays. Check in game.

## 3. Crumbs and sound

- [x] 3.1 `src/rules/eat.rs`: when the effects are due (vanilla `Consumable.shouldEmitParticlesAndSounds`), the
      crumbs' places and motion (vanilla `LivingEntity.spawnItemParticles`), the volume and pitch. Check: unit tests.
- [x] 3.2 `src/server/eat.rs`: the sound during the meal and at its end; `src/look/crumbs.rs`: the crumbs on each
      client (changed from server-sent crumbs, see the proposal). Checked in game: `horizon-ctl status` `heard`
      counts `minecraft:entity.generic.eat` 21 to 29 over one meal (the probe hook's `eprintln` reaches no log), and
      the `item` particles go up by 5 a beat and 16 at the end; crumbs in the shots.

## 4. In game and finish

- [x] 4.1 A hurt guard eating, BSL if the shaders load: front and side shots mid-meal, 4 frames of the bob and the
      crumbs. "Mods are missing" checked.
- [x] 4.2 Version 0.9.1, the README line on eating; commit and push.

## 5. Added by the owner during the work (2026-12-09)

- [x] 5.1 Doors (`rules::door`, `server::door`): unit tests of the door cells ahead, the close and the sound; in
      game a guard sent home from 55 blocks away walks to a closed oak door, the door opens, and nobody teleports it.
- [x] 5.2 Defaults: `stuck_seconds` 10, `max_per_village` 8, `min_per_village` 2 (unit tests: 0 villagers 0
      guards, 1 and 3 get 2, 9 get 3, 24 get 8).
- [ ] 5.3 Guards that run to a bed at night and do not fall asleep: not looked into (the owner: leave it unless
      quick).
