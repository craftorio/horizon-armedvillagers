# Guard eating: a pose, crumbs and the sound

## Why

A hurt guard eats a bread when its rest starts (`src/rules/eat.rs`, `src/server/eat.rs`, Armed Villagers 0.9.0):
the server puts the bread in its main hand and starts the vanilla use of the item for 1.6 s. But the client draws
the guard with our own model and pose (`src/look/`), so the guard only holds the bread low as it holds a sword. No
crumbs were seen, and the owner heard no eating sound on the dev server (2026-12-09): the use of an item on a mob
makes neither.

A player must see that a guard eats: it explains why its health jumps, and it is what vanilla's players, foxes
and witches show.

Nothing new is added to the game: the meal, its rule and its heal stay as they are.

## What changes

- The synced guard mark (`armed_villagers:guard_look`) gets the meal state: none, eating, or stopped by a hit. A
  client cannot read the use of an item of another entity (`used_item_hand` answers only for the local player,
  and `LivingRenderState` has no use state), so the server tells it.
- `src/look/pose.rs`: an eating pose. The arm with the bread is raised to the mouth with the angles of vanilla's
  `HumanoidModel` horn pose (`TOOT_HORN`: pitch `clamp(head pitch, -1.2, 1.2) - 85 deg`, yaw `head yaw - 30 deg`),
  as vanilla has no third-person eating pose. The arm and the head bob with vanilla's first-person eat rhythm
  (`ItemInHandRenderer.applyEatTransform`: `|cos(t / 4 * PI)|`, a beat every 4 ticks, until 80% of the use). The
  pose blends in, blends back when the meal ends, and ends at once when a hit stops it. The other hand keeps its
  shield.
- `src/server/eat.rs`: the server plays `minecraft:entity.generic.eat` as vanilla's
  `Consumable.emitParticlesAndSounds` does: every 4 ticks after the first 7 ticks, and once more when the meal is
  done. Volume 0.5 or 1, pitch `1 + (r1 - r2) * 0.2`. No burp: vanilla's burp is a player's, and a villager does not
  burp.
- `src/look/crumbs.rs`: each client makes the bread crumbs (`minecraft:item` particles of the bread, the game's own
  eating sprites through `item_particle_options`) at the guard's mouth on the same beats, 5 a beat and 16 at the end,
  as vanilla's client makes a remote eater's crumbs. Changed from the first plan (server-sent particles), 2026-12-09:
  no packets, and the same sprites as the game's own eating.

## Also in this change (the owner, 2026-12-09)

- Doors: a guard the mod walks (`move_to`, the mod's own paths) never opened a door, because the brain's
  `InteractWithDoor` opens doors only on paths it walks itself; the guard stood at the door until the stuck rule
  moved it. `src/rules/door.rs` and `src/server/door.rs` open a shut wooden or copper door just ahead of a walking
  guard (from its move control's wanted position) and close it once the guard is through, with the door's sound.
- Defaults: `[home] stuck_seconds` 10 (was 60), `[guards] max_per_village` 8 (was 6), and a new
  `[guards] min_per_village` 2: a village with any villager gets at least two guards.

## Not changed

The rule: eat when the rest starts and at least `eat_heal` is missing, not again within `eat_cooldown_seconds`.

## Horizon

No Horizon change. A mob's use-item state is not readable on a client; the mark carries the meal instead.
