# Armed Villagers — WebAssembly `.hmod`

Craftorio's village guards (private for now). Based on Guard Villagers 0.8.0 by CGRLabs (MIT) and ideas from
seymourimadeit's Guard Villagers (MIT code).


Guard Villagers 0.8.0 for Horizon's sandboxed mod API, by CGRLabs (MIT). This is the Craftorio fork, branch
`horizon`: the mod sits at the repository root and builds against craftorio/horizon (`HORIZON_COMMIT`).

- **id:** `armed_villagers`
- **kind:** WebAssembly (`mod`, side `both`)
- **Target:** `wasm32-wasip1`

## Behaviour

On each server-side level tick the mod surveys villagers and groups nearby villagers into villages. A village
gets one guard for every three villagers (`ceil(villagers / 3)`; the ratio is a setting). Guards are persistent
villagers marked with a mod-owned tag. Each carries iron armour and an iron sword, every second one a shield too
(no archers: see below). Guards get melee, hurt-by-target and nearest-hostile goals. A baby born near a guard
grows up into a guard when the village is short, and a surplus guard goes to a neighbouring village before a new
one is added.

- **Alert.** When a plain villager is hurt by a mob or a player, the guards within `[alert] range` of it attack the
  attacker. (Hit a guard and its mates already come, through `HurtByTarget`.)
- **Alert on a golem.** A hit on an iron golem calls the guards the same way. A sleeping guard is woken first, then
  it gets the target.
- **Sleep and danger.** Guards sleep at night as villagers do. A hostile mob (the `[enemies]` list) within
  `[sleep] wake_radius` of a sleeping guard or of its village wakes the guard, and it gets the nearest hostile as its
  target. While the danger lasts, the `can_continue_sleeping` hook keeps the guard up. The check runs twice a second,
  so the villager brain does not lay it down and wake it every tick. Rules: `src/rules/sleep.rs`.
- **Care.** Once a second each guard looks around. A hurt guard near a cleric villager gets health and heart
  particles; a guard near a toolsmith, weaponsmith or armourer gets durability back on its sword, shield and armour;
  a guard that was not hurt for a while heals slowly. Each guard has a daily limit of cleric heals and smith
  repairs. The counts of one day are kept in memory, so a restart gives a fresh day.
- **No archers.** The engine has no ranged attack goal for a villager yet, so no guard carries a crossbow. One
  place decides it, `rules::ranged_goal_available()`, which returns false. A future engine goal
  (`RangedCrossbowAttack`, see craftorio-launcher `docs/horizon-fork.md`) turns archers on: every third guard then
  gets a crossbow.

The rules are host-free (`src/rules.rs`, `src/rules/care.rs`) and covered by unit tests. `src/server.rs` and
`src/server/` are the thin adapter to Horizon handles, goals, equipment and item keys.

## Config

`armed_villagers.toml` (a server config, per world; the game reads it again when it changes). A key that is
missing keeps its default; a file that does not parse is logged and the settings from before stay. The default file
is `examples/armed_villagers.toml`.

| Key | Default | Meaning |
|---|---|---|
| `[guards] guards`, `villagers` | 1, 3 | guards for every `villagers` villagers, rounded up |
| `[guards] village_radius` | 32 | how far a guard may be from its village, blocks |
| `[guards] breed_radius` | 5 | a baby born this close to a guard becomes a guard |
| `[guards] speed_bonus` | 0.62 | extra walking speed of a guard |
| `[guards] chase_speed` | 1.5 | speed multiplier while running to a target |
| `[alert] range` | 32 | guards this close to a hit villager attack the attacker; 0 turns it off |
| `[sleep] wake_radius` | 16 | a hostile mob this close to a sleeping guard or its village wakes it; 0 turns it off |
| `[enemies] hostile_species` | zombies, skeletons, raiders and more | species a guard hunts unprovoked (no creepers) |
| `[healing] interval_seconds` | 4 | seconds between two care rounds of a guard |
| `[healing] cleric_range`, `cleric_heal`, `cleric_heals_per_day` | 8, 4, 12 | a cleric's heal: range in blocks, health, limit for each game day |
| `[healing] smith_range`, `smith_repair`, `smith_repairs_per_day` | 8, 25, 12 | a smith's repair: range, durability for each piece, limit for each game day |
| `[healing] rest_after_seconds`, `rest_heal`, `rest_interval_seconds` | 30, 1, 10 | a guard not hurt for 30 s heals 1 every 10 s |

## Look

On the client each guard is drawn as a guard of seymourimadeit's Guard Villagers instead of a villager
(`src/look/`, OpenSpec change `guard-look`). The server keeps a small synced mark on each guard
(`armed_villagers:guard_look`): its villager type, whether it is aggressive, a count of its hits, and what it wears
and holds (a client cannot read another entity's equipment). The client hides the villager's model parts of a guard
(`render_living_pre`, so the name tag and the shadow stay) and a layer on `minecraft:villager` draws the guard model
in the villager's model frame: the base texture, the biome texture of its villager type (plains for a type with
none), the armour with dye and glint, the items in its hands, the shoulder pads without a chestplate. It walks,
turns its head, raises its weapon while aggressive, swings at each hit, is tinted red when hurt, and lies in its bed
and falls over as a villager does.

`armed_villagers-client.toml` (a client config, this computer only; read when the game starts):

| Key | Default | Meaning |
|---|---|---|
| `[look] enabled` | true | false draws guards as plain villagers (for a slow computer) |

The textures are copied from the original and All Rights Reserved: this repository stays private until each file
in `docs/replace-before-public.md` is redrawn. See `NOTICE.md`.

## Build and check

`make check` runs the line limit, `cargo fmt --check`, clippy with `-D warnings` and the tests. The wasm package is
built by `make horizon-mods` of craftorio-launcher (see `docs/decisions.md` there). See `NOTICE.md` for credits.
