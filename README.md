<!-- The player's page of Armed Villagers. Developer notes are at the end and in docs/. The in-game pictures were taken
     with BSL Shaders by capttatsu. -->

# Armed Villagers

![Three figures on a stone slab in a village: a villager in a straw hat between two guards, each guard in a brown coat
with grey shoulder pads and a patch over one eye, one with a sword and one with a sword and a shield.](docs/images/hero.webp)

*A villager and two of the guards that his village raised: a sword on each side and a shield on the right.*

**Your villagers are no longer helpless: every village now raises its own guard.**

Armed Villagers is a mod for [Horizon](https://playhorizon.dev) (Minecraft Java Edition 26.3). It gives each village
one sword-carrying guard for every three villagers, dresses the guards in coats of their land, and teaches them to
sleep at night, to wake when a monster comes and to stand together when a villager is hit.

## Contents

- [At a glance](#at-a-glance)
- [Installation](#installation)
- [One guard for every three villagers](#one-guard-for-every-three-villagers)
- [The look of a guard](#the-look-of-a-guard)
- [Guards defend the village](#guards-defend-the-village)
- [Sleep, and waking on danger](#sleep-and-waking-on-danger)
- [The cleric heals, the smith repairs](#the-cleric-heals-the-smith-repairs)
- [For server owners](#for-server-owners)
- [Compatibility and performance](#compatibility-and-performance)
- [Licence](#licence)
- [Credits](#credits)
- [For developers](#for-developers)

## At a glance

- **One guard for every three villagers**, with an iron sword; every second guard carries a shield too.
- **A look of its own**: a coat in the colour of the village's land, grey shoulder pads, one of four heads. At most
  four guards in ten wear armour, and then only some of the pieces, as vanilla's zombies do.
- **They defend the village.** A villager hurt by a monster or a player, or an iron golem that is hit, calls the guards
  within 32 blocks. Guards also hunt the monsters that come near the village.
- **They sleep at night**, and a monster near the village wakes them and keeps them on their feet until it is gone.
- **They look after each other.** A cleric heals a hurt guard and a smith repairs its sword, shield and armour.
- **Cheap to draw**: twenty guards in view cost about 3.5 ms of frame time more than twenty plain villagers.
- **Every number is a setting** (see [For server owners](#for-server-owners)).

## Installation

Armed Villagers is a WebAssembly mod (`armed_villagers.hmod`). It is needed on the server and on every client.

**It needs two engine changes that upstream Horizon does not have yet.** Both are prepared as upstream merge requests:

- **Kept models** (`keep_model`, `kept_model`, `free_model`): the guard's model is handed to the game once and drawn
  by handle, which is what makes twenty guards cost little. Branch `perf/mods-kept-models` of
  [craftorio/horizon](https://gitlab.com/craftorio/horizon).
- **The model frame** (`draw.model_frame()`): the guard is drawn in the pose vanilla drew the villager in, so it lies
  in its bed and falls over when it dies with no maths of its own. Branch `feature/mods-model-frame` of the same
  repository.

**On upstream Horizon the mod is refused when it loads until both merge requests are in.** Until then it runs on
Craftorio's own Horizon build, which has both.

1. Put `armed_villagers.hmod` into the `horizon-mods` folder of the server and of each client.
2. Turn the mod on in `horizon-mods.txt` with the line `mod.armed_villagers:true`.
3. Start the game. A server writes its settings file `armed_villagers.toml` (see below) and reads it again whenever it
   changes.

## One guard for every three villagers

![A village street: guards in brown coats stand among villagers in robes and a baby, between two torches.](docs/images/village-street.webp)

*Guards among the villagers on a village street. A guard is a villager that the mod armed, so it keeps its place in the village.*

Each level tick the mod surveys the villagers and groups the ones that stand near each other into a village. A village
gets `ceil(villagers / 3)` guards: four villagers get two, nine get three. The ratio is a setting.

- **No hiring.** The mod chooses a villager for each guard. It becomes a persistent villager with a mod tag, an iron
  sword and, in every second case, a shield.
- **No job.** A guard is a nitwit: it never takes a job site, so a guard near a farm does not become a farmer, and no
  profession clothing shows under the guard look. A guard that held a job before (an older world) gives it up.
- **Growing up.** A baby born within 5 blocks of a guard grows up into a guard when the village is short of one.
- **Moving.** A surplus guard walks to a neighbouring village before a new guard is added.
- **Swordsmen only.** Archers are a separate mod.

## The look of a guard

![One guard close up in a coat with grey shoulder pads and a belt with a buckle, a sword hanging low in its right
hand.](docs/images/guard-close.webp)

*A guard close up. The coat has a laced neck, a belt with an iron buckle, grey shoulder pads over dark sleeves and
boots with folded cuffs. The sword is held low until there is a fight.*

On the client, a guard is drawn by the mod as a tall villager of its village: the villager's own head and nose, and a
body with its arms at its sides. It is made of four layers:

1. the vanilla villager skin;
2. the vanilla layer of its villager type (a hood, a hat);
3. our coat, in the colour of the robe of the guard's villager type;
4. its head: hair or none, and a patch over one eye or none.

### A coat by villager type

![Four guards in a row, in coats of orange, yellow, brown and red.](docs/images/types.webp)

*The coat takes the main colour of the robe of vanilla's villager type: sand for a desert village, red for a savanna,
green for a swamp, brown for the plains, and so on. Seven types, seven coats.*

### Four heads

![Four guard heads side by side: a bald head, a bald head with an eye patch, a head with brown hair and a head with
brown hair and an eye patch.](docs/images/heads.webp)

*A guard is bald or has shaggy brown hair, and wears a patch over one eye or not: four heads. Each guard keeps the head
that it got the first time it was seen.*

### Armour for some

<img src="docs/images/armour.webp" width="49%" alt="A guard in an iron helmet, an iron chestplate and iron boots, a sword in its hand.">
<img src="docs/images/armour-shield.webp" width="49%" alt="A guard with iron armour on its head, chest and feet and a shield on its left arm.">

*Left: a guard in a partial set of iron. Right: the same guard with a shield, which every second guard has.*

Only some guards wear armour, and a guard with armour wears only some pieces, as vanilla's zombies do: by default 40%
of the guards are armoured, and each armoured guard has a helmet in 42% of the cases, a chestplate in 56%, leggings in
75% and boots in all of them (and at least one piece). The set is chosen once and kept. The armour is vanilla's own:
the same models and textures as on a zombie villager, dyed leather with its dye, and the enchantment glint.

A guard that is hit turns red, as other mobs do. It walks, turns its head, lies in its bed and falls over when it dies, as a villager does. Within 32 blocks it
shows all four layers; farther away only the vanilla skin, the villager type layer and its armour, which is cheaper.

## Guards defend the village

![A guard with a sword in front of two zombies at night, on a stone slab with beds.](docs/images/night-alert.webp)

*At night: two zombies reach a guard at the beds, and it swings its sword.*

- **A villager is hurt.** When a plain villager is hurt by a monster or a player, the guards within 32 blocks of it
  attack the attacker.
- **A guard is hit.** Its mates already come, through the villager's own "hurt by" rule.
- **An iron golem is hit.** The guards come as for a villager. A guard that sleeps is woken first.
- **Hunting.** Guards attack the hostile species of the list in the settings (zombies, skeletons, raiders and more;
  creepers are left out on purpose) without being hit first.
- **How a guard fights.** A guard walks at a villager's pace and runs only to reach its target (at 0.45, about twice
  a zombie's speed). It goes straight at its target and keeps at it: the villager's own fear of monsters, which made
  guards run in circles and be bitten from behind, does not move a guard that has a target.
- **Its numbers.** A guard has 24 health, as a vindicator has (a villager has 20). A villager has no attack damage
  of its own, so its blow would be the sword's 5 alone; the mod adds 3 to each blow of a guard, so it kills a zombie
  in three hits, and gives the blow a small push. One guard beats one zombie, and two guards beat four zombies at
  night (see the tests in [For developers](#for-developers)).
- **Its shield.** A guard with a shield blocks blows from its front, as a player's raised shield does, except for
  half a second after its own swing. Blows from the side and from behind go through, so a guard among several
  monsters still takes hits.
- **Far villages.** With Craftorio Ascension, a monster far from the world spawn has a level and is stronger. A guard
  then gets a level from the same rule (one for each 128 blocks from the spawn) and grows as a monster does: +4%
  health, +3% damage and +0.08 armour a level. Without Ascension guards have no level. The setting `[levels] mode`
  turns it on or off.
- **The pose.** A guard holds its sword low at rest. In a fight it raises the sword and the shield arm, and each hit
  is a swing: the arm goes up overhead, strikes down and comes back, and the body turns with it.

## Sleep, and waking on danger

![Two guards asleep in red beds side by side at night, a lantern between them, their swords put away.](docs/images/night-bed.webp)

*Guards sleep at night as villagers do.*

- A hostile monster within 16 blocks of a sleeping guard, or of its village, wakes the guard, and it goes for the
  nearest hostile monster.
- While the danger lasts, the guard cannot be put back to bed. The check runs twice a second, so a guard is not laid
  down and woken every tick.

## The cleric heals, the smith repairs

Each guard looks around on a regular round (every 4 seconds by default).

- **A cleric** within 8 blocks heals a hurt guard by 4 health, with heart particles.
- **A toolsmith, a weaponsmith or an armourer** within 8 blocks gives durability back to the guard's sword, shield and
  armour: 25 points for each piece.
- **Rest.** A guard that was not hurt for 30 seconds heals 1 health every 10 seconds.
- **Daily limits.** Each guard gets at most 12 cleric heals and 12 smith repairs for each game day. The counts of a
  day are kept in memory, so a restart gives a fresh day.

## For server owners

### Settings

The settings are in `armed_villagers.toml`, a server config for each world, and the game reads it again when it
changes. A key that is missing keeps its default; a file that does not parse is logged and the settings from before
stay. The default file is [`examples/armed_villagers.toml`](examples/armed_villagers.toml).

| Key | Default | What it does |
|---|---|---|
| `[guards] guards`, `villagers` | `1`, `3` | Guards for every `villagers` villagers of a village, rounded up. |
| `[guards] village_radius` | `32.0` | How far a guard may be from the villagers of its village, in blocks. |
| `[guards] breed_radius` | `5.0` | A baby born this close to a guard becomes a guard. |
| `[guards] speed_bonus` | `0.0` | Extra walking speed of a guard, on top of a villager's own 0.5. |
| `[guards] chase_speed` | `0.9` | Speed multiplier while a guard runs to its target: 0.45, about twice a zombie's. |
| `[combat] max_health` | `24.0` | A guard's max health (a vindicator's; a villager has 20). |
| `[combat] attack_bonus` | `3.0` | Added to each blow, on top of the iron sword's 5. |
| `[combat] knockback` | `0.5` | The extra push of a guard's blow. |
| `[combat] shield` | `true` | A guard with a shield blocks blows from its front. |
| `[levels] mode` | `auto` | Guard levels: `auto` only with Craftorio Ascension, `distance` always, `off` never. |
| `[levels] blocks_per_level`, `min`, `max` | `128.0`, `1`, `60` | The level is `min` plus one for each 128 blocks from the world spawn, at most `max` (Ascension's rule). |
| `[levels] health_per_level`, `damage_per_level`, `armour_per_level` | `0.04`, `0.03`, `0.08` | What a level adds: a share of the health, a share of the blow, armour points (Ascension's numbers). |
| `[alert] range` | `32.0` | Guards this close to a hurt villager or a hit golem attack the attacker. `0` turns it off. |
| `[sleep] wake_radius` | `16.0` | A hostile mob this close to a sleeping guard or to its village wakes the guard. `0` turns it off. |
| `[armour] armoured` | `0.4` | The share of guards that wear any armour, 0 to 1. The others wear only their coat. |
| `[armour] head`, `chest`, `legs`, `feet` | `0.42`, `0.56`, `0.75`, `1.0` | For an armoured guard, the chance of each piece (vanilla's zombie on Normal); at least one is given. |
| `[enemies] hostile_species` | zombies, skeletons, raiders and more | The species a guard hunts without being hit first (no creepers). |
| `[healing] interval_seconds` | `4` | Seconds between two care rounds of a guard. |
| `[healing] cleric_range`, `cleric_heal` | `8.0`, `4.0` | A cleric's reach in blocks and the health it gives. |
| `[healing] cleric_heals_per_day` | `12` | The most heals one guard gets from clerics in a game day. |
| `[healing] smith_range`, `smith_repair` | `8.0`, `25` | A smith's reach in blocks and the durability it gives each piece. |
| `[healing] smith_repairs_per_day` | `12` | The most repairs one guard gets from smiths in a game day. |
| `[healing] rest_after_seconds`, `rest_heal`, `rest_interval_seconds` | `30`, `1.0`, `10` | A guard not hurt for 30 s heals 1 every 10 s. |

Each key is explained in the comments of the example file.

## Compatibility and performance

- **Game:** Horizon for Minecraft Java Edition 26.3 with the kept-models calls and `draw.model_frame()`: today
  Craftorio's Horizon build; upstream Horizon once both merge requests are in (see [Installation](#installation)). The mod is needed on the server and on the client.
- **Needs:** nothing else. It works on its own; it uses no other mod. With Craftorio Ascension loaded, guards get
  levels as its monsters do (`[levels] mode`).
- **Other mods:** a guard is a vanilla villager of the world, marked with a tag, so other mods see a villager.
- **Performance:** the guard's model is kept by the game and drawn by handle, so a guard costs little more than a
  villager. Measured on an Apple M3 Pro (Metal, 960 x 540, release build, six benches of ten seconds), with twenty
  guards in view against twenty plain villagers in view, the render thread's `prepare` phase (where a mod's entity layer
  runs) took about **3.5 to 3.8 ms** more: 6.8 ms against 3.0 ms on the last run, on a machine that was busy with other
  work (3.55 ms on an idle one). Without the kept-models calls the same look cost about 27 ms. A guard farther than 32
  blocks is cheaper still.

## Licence

LGPL-3.0-or-later (`LICENSE`, `LICENSES/`), as the Horizon engine. The mod is built on a WebAssembly port that is under
the MIT licence, whose notice stays in [`NOTICE.md`](NOTICE.md). The art is ours: no pixel of another mod is in it,
and the vanilla villager textures are drawn by name and not shipped.

## Credits

- **[CGR-Labs](https://github.com/CGR-Labs/guard-villagers)**: the WebAssembly port of Guard Villagers (MIT) that this
  mod is built on. Thank you for making the base that this grew from: the working mod that the village rules, the
  goals and the alert of the guards grow out of.
- **[seymourimadeit](https://github.com/seymourimadeit/guardvillagers)**: the original Guard Villagers for Java Minecraft.
  Thank you for the design that inspired it: a village that keeps its own guards, with sword, shield and armour. We keep
  no code and no art of it; it is the idea that we took.
- **The art**: the coats, the heads and the hair are sampled from the owner's own reference pictures, which he made.
  The coat colours are the colours of vanilla's villager robes. The in-game pictures on this page were taken with
  [BSL Shaders](https://modrinth.com/shader/bsl-shaders) by capttatsu.

## For developers

- `make check` runs the line limit, `cargo fmt --check`, clippy with `-D warnings` and the tests. The WebAssembly
  package is built by `make horizon-mods` of craftorio-launcher.
- The mod builds against the mod API of the Horizon checkout beside it; the look needs the API with the kept-models calls
  and `draw.model_frame()` (Craftorio's Horizon fork; upstream merge request branches `perf/mods-kept-models` and
  `feature/mods-model-frame`).
- `src/rules.rs` and `src/rules/` hold the village rules, host-free and covered by unit tests; `src/server.rs` and
  `src/server/` are the thin adapter to Horizon. `src/look/` is the client look: the model (`model.rs`), the pose
  (`pose.rs`, pure functions), the armour (`armour.rs`, vanilla's zombie villager layers), the draw (`draw.rs`).
- The clothing art is rebuilt with `make clothing-art`; [`docs/clothing-layout.md`](docs/clothing-layout.md) tells an
  artist where each part lies on the texture.
- The fight numbers were tested in game (2026-12-08, Horizon 18bf2b72be, ten rounds each, an open field at night,
  zombies without gear). Before the fix one guard beat one zombie with 2 to 5 health left, and two guards lost to
  four zombies in 10 rounds of 10. With the defaults:

  | Duel | No levels | Ascension, near (level 2) | 1000 blocks (level 10) | 4000 blocks (level 33) |
  |---|---|---|---|---|
  | 1 guard, no armour, vs 1 zombie | 10/10 | 10/10 | 10/10 | 10/10 |
  | 1 guard, iron armour, vs 1 zombie | 10/10 | 10/10 | 10/10 | 10/10 |
  | 2 guards vs 4 zombies | 10/10 | 8/10 | 10/10 | 9/10 |

  With Ascension but `[levels] mode = "off"`, at 4000 blocks (zombies of level 32: 45.6 health, a 5.9 blow) a guard
  without armour won 5 of 10, one in iron 10 of 10, and two guards lost to four zombies in 10 rounds of 10.
  Without levels the two guards won 10 of 10 both without armour and with the default armour share; with levels
  they wore the default armour share.
- The changes are planned in `openspec/changes/`; credits and licences are in [`NOTICE.md`](NOTICE.md).
