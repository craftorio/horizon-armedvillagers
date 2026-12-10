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
- [The guard spawn egg](#the-guard-spawn-egg)
- [Drops](#drops)
- [For server owners](#for-server-owners)
- [Compatibility and performance](#compatibility-and-performance)
- [Licence](#licence)
- [Credits](#credits)
- [For developers](#for-developers)

## At a glance

- **One guard for every three villagers**, with an iron sword or an iron axe; every second guard carries a shield
  too. A lost guard is replaced later, one a day, never in the middle of a fight; a villager with a job never
  becomes a guard, and guards keep no beds.
- **A look of its own**: a coat in the colour of the village's land, grey shoulder pads, a bald head with or without
  an eye patch. At most four guards in ten wear armour, only some of the pieces, as vanilla's zombies do, of leather
  in the coat's colour, chainmail or iron.
- **They keep to their village.** A guard fights the monsters in and near its village and the ones that attack its
  people, the most urgent first, and never chases one farther than 48 blocks from home. It leaves endermen and other
  neutral mobs alone until they attack someone, and gives up a monster it cannot reach.
- **They keep watch at night.** Most guards sleep, but some always stay awake and walk the village; a monster near
  the village wakes the sleepers.
- **They look after each other.** Out of a fight a guard heals slowly on its own; a cleric heals it faster and a
  smith repairs its weapon, shield and armour.
- **Cheap to draw**: twenty guards in view cost about 3.5 ms of frame time more than twenty plain villagers.
- **Every number is a setting** (see [For server owners](#for-server-owners)).

## Installation

Armed Villagers is a WebAssembly mod (`armed_villagers.hmod`). It is needed on the server and on every client.

**It needs two engine changes that upstream Horizon does not have yet.** Both are open upstream pull requests:

- **Kept models** (`keep_model`, `kept_model`, `free_model`): the guard's model is handed to the game once and drawn
  by handle, which is what makes twenty guards cost little. Branch `perf/mods-kept-models` of
  [craftorio/horizon](https://gitlab.com/craftorio/horizon).
- **The model frame** (`draw.model_frame()`): the guard is drawn in the pose vanilla drew the villager in, so it lies
  in its bed and falls over when it dies with no maths of its own. Branch `feature/mods-model-frame` of the same
  repository.

**On upstream Horizon the mod is refused when it loads until both pull requests are in.** Until then it runs on
Craftorio's own Horizon build, which has both. For the same reason there is no community build on GitHub yet: the
releases of our mods are built against plain upstream Horizon, and the release workflow of this mod stops at once
with the reason in `HORIZON_UPSTREAM_BLOCKED` (upstream pull requests
[#21456](https://github.com/horizon-rust/horizon/pull/21456) and
[#21457](https://github.com/horizon-rust/horizon/pull/21457), moved from GitLab !21471 and !21472). A watch builds the mod against the newest
upstream main every 3 days (`.github/workflows/upstream-watch.yml`): it passes while the only errors are the calls
that the `calls:` line of `HORIZON_UPSTREAM_BLOCKED` names, says so when upstream has them all, and fails when
something new breaks.

1. Put `armed_villagers.hmod` into the `horizon-mods` folder of the server and of each client.
2. Turn the mod on in `horizon-mods.txt` with the line `mod.armed_villagers:true`.
3. Start the game. A server writes its settings file `armed_villagers.toml` (see below) and reads it again whenever it
   changes.

## One guard for every three villagers

![A village street: guards in brown coats stand among villagers in robes and a baby, between two torches.](docs/images/village-street.webp)

*Guards among the villagers on a village street. A guard is a villager that the mod armed, so it keeps its place in the village.*

Each level tick the mod surveys the villagers and groups the ones that stand near each other into a village. A village
gets `ceil(villagers / 3)` guards, counted from its living villagers that are not guards, but at least two and at most
eight: one to six villagers get two, nine get three, and 24 or more get eight. A village with no living villagers gets
none. The ratio, the smallest count and the cap are settings.

- **Who becomes a guard.** A grown villager of the village without a job (no profession yet, or a nitwit) takes
  up arms when there is one, so the village does not grow; otherwise a new villager steps out where one of the
  villagers stands. A villager with a profession never becomes a guard. A village with no living villagers gets no
  guards at all.
- **Arming.** A guard is a persistent villager with a mod tag, an iron sword or axe and, in every second case, a
  shield.
- **Coming back.** A village the mod meets for the first time gets all its guards at once. Once it has guards, a
  guard it loses is not replaced at once: the village gets one new guard each game day (20 minutes), and only while
  no monster is near.
- **No bed of its own.** The beds are the villagers': a bed a guard kept would be taken from a villager without
  one, and by vanilla's rule villagers breed only when a free bed is near for the baby. So by day a guard lets go of
  any bed it claimed. At night it may sleep in a bed that no villager holds (a villager's bed is never free to
  take); with none free it keeps watch.
- **No job.** A guard is a nitwit: it never takes a job site, so a guard near a farm does not become a farmer, and no
  profession clothing shows under the guard look. A guard that held a job before (an older world) gives it up.
- **Growing up.** A baby born within 5 blocks of a guard grows up into a guard, unless it found a job first.
- **Moving.** A surplus guard walks to a neighbouring village before a new guard is added.
- **Swords and axes.** Seven guards in ten carry an iron sword, three an iron axe. Archers are a separate mod.

![A guard in its brown coat stands on grass with an iron axe held low in its right hand.](docs/images/axe-guard.webp)

*A guard with an iron axe. Each guard keeps the weapon it got first.*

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
4. its face: a patch over one eye, or none.

### A coat by villager type

![Four guards in a row, in coats of orange, yellow, brown and red.](docs/images/types.webp)

*The coat takes the main colour of the robe of vanilla's villager type: sand for a desert village, red for a savanna,
green for a swamp, brown for the plains, and so on. Seven types, seven coats.*

### Two faces

![Two bald guard heads side by side: one plain, one with a patch over one eye.](docs/images/heads.webp)

*Every guard is bald, as a villager is, and wears a patch over one eye or not. Each guard keeps the face that it got
the first time it was seen.*

### Armour for some

<img src="docs/images/armour.webp" width="49%" alt="A guard in an iron helmet, an iron chestplate and iron boots, a sword in its hand.">
<img src="docs/images/armour-shield.webp" width="49%" alt="A guard with iron armour on its head, chest and feet and a shield on its left arm.">

*Left: a guard in a partial set of iron. Right: the same guard with a shield, which every second guard has.*

Only some guards wear armour, and a guard with armour wears only some pieces, as vanilla's zombies do: by default 40%
of the guards are armoured, and each armoured guard has a helmet in 42% of the cases, a chestplate in 56%, leggings in
75% and boots in all of them (and at least one piece). Each piece is leather dyed in the colour of the guard's coat
(60%), chainmail (25%) or iron (15%). The set and the materials are chosen once and kept. The armour is vanilla's own:
the same models and textures as on a zombie villager, dyed leather with its dye, and the enchantment glint. It
counts as on any mob: full iron (15 points) takes half off a blow of 5.

![Three guards side by side in full sets: leather dyed in the brown of their coat, chainmail, iron.](docs/images/armour-materials.webp)

*The three materials, here as full sets: leather in the coat's colour, chainmail and iron. A guard in the game wears
only some of the pieces, and may mix the materials.*

A guard that is hit turns red, as other mobs do. It walks, turns its head, lies in its bed and falls over when it dies, as a villager does. It
shows all four layers within 48 blocks; farther away only the vanilla skin, the villager type layer and its armour,
which is cheaper.

## Guards defend the village

![A guard with a sword in front of two zombies at night, on a stone slab with beds.](docs/images/night-alert.webp)

*At night: two zombies reach a guard at the beds, and it swings its sword.*

- **Its home.** Each guard belongs to a village (see [One guard for every three
  villagers](#one-guard-for-every-three-villagers)), and its home is the village's centre: the middle of where the
  village's villagers stand. The village area is 32 blocks round it, and 8 more count as a margin.
- **Whom it fights.** A guard fights a hostile monster inside the area or the margin, one that attacks a villager
  or a guard, or one within 8 blocks of a villager. The most urgent comes first: a monster that attacks a villager,
  then one near a villager, then the rest, the nearest to the guard first. A guard switches only for a more urgent
  one, so it does not dither between two.
- **The leash.** A guard never fights farther than 48 blocks from home. Past that it drops its target and walks back
  until it is well inside the village; a monster that runs off is let go. An idle guard outside the area walks back
  in; otherwise by day it lives as a villager does: it goes to the meeting point, gossips and wanders.
- **A villager is hurt.** When a plain villager is hurt by a monster or a player, the guards within 32 blocks of it
  attack the attacker. A guard that is hit calls its mates through the villager's own "hurt by" rule. A hit on an
  iron golem calls the guards as a hit on a villager does; a guard that sleeps is woken first.
- **Which monsters.** By what vanilla's mobs hunt:

  | Mobs | A guard fights one |
  |---|---|
  | The villager hunters: zombies, husks, drowned, zombie villagers, the raiders (pillagers, vindicators, evokers, illusioners, ravagers, vexes), zoglins | first, without waiting |
  | Other hostiles: skeletons, strays, bogged, witches, slimes, silverfish, spiders and more | when it comes within 5 blocks of a villager, or while it attacks someone of the village |
  | Neutral mobs (endermen, wolves, piglins, bees...), animals and the mobs of other mods | only while it attacks a villager, a guard or a player near the village |
  | Creepers, iron golems, snow golems | never |

- **Creepers.** A guard never fights a creeper (a blow makes one blow up in the village; vanilla's iron golem leaves
  them alone too). A guard within 6 blocks of one steps back from it, in a fight too, and runs when it is about to
  blow up; it does not go for a monster that stands beside a creeper.
- **Out of reach.** A guard that does not get nearer to its target for 5 seconds (the target stands across water,
  on a pillar or in a hole) gives it up and leaves it alone until that mob moves away from where it stood or attacks
  someone. A mob in the air more than 2.5 blocks above a guard is never a target. Guards do not walk into water.
  A guard does not choose a monster it cannot see (behind a wall, in a cave under the village) unless that
  monster attacks someone, and gives up a target out of its sight for 2 seconds, or at once when it is out of
  sight more than 3 blocks below the guard's feet; it then leaves it alone as above. It turns its head only to a
  target it sees.
- **No big drops.** A guard runs to its target and walks its night watch on paths the mod finds itself, which never
  step down more than one block, so it does not jump into a trench or a pit. Vanilla's paths drop up to three
  blocks, and the mod cannot change that. A target with no such path near (across a trench, in a pit) is given up
  as above. The walk home and the villager's own day life still use vanilla's paths; a knock can still throw a
  guard into a hole. For those cases there is the next rule.
- **Doors.** A guard the mod walks (home, to a fight, on watch) opens a shut wooden or copper door just ahead of it
  and closes it behind it, with the door's sound, as a villager does on its own walks. Vanilla's brain opens doors
  only on the paths it walks itself, so before 0.9.1 such a guard stood at the door until the stuck rule moved it.
- **Stuck guards.** A guard that cannot get where it should is moved to an open spot near the village centre after
  10 seconds: one outside the village (its radius and margin), not fighting, that came no nearer home, and one
  penned in anywhere, in or out of the village (a fenced farm, a pit; the ground it can walk to is small and closed,
  and does not hold the centre). It is moved only when no player sees it or the spot: none within 64 blocks has it
  less than 60 degrees off its look with no block between, and none stands within 4 blocks. Otherwise it waits. It
  is never moved asleep, riding or on a lead.
- **How a guard fights.** A guard walks at a villager's pace and runs to reach its target at about 4.8
  blocks a second, a little faster than it walks home (4.3) or a villager flees (4.1); a zombie walks 2.4. It faces its target, not the player near it, and goes straight at it:
  the villager's own fear of monsters, which made guards run in circles and be bitten from behind, does not move a
  guard that has a target.
- **Its numbers.** A guard has 24 health, as a vindicator has (a villager has 20). A villager has no attack damage
  of its own, so its blow is its weapon's alone: 5 for an iron sword, 9 for an iron axe. The mod adds 3 to a
  sword's blow (8) and nothing to an axe's (9), so both kill a zombie in three hits, and gives each blow a small push.
  A guard strikes once a second with either weapon. One guard beats one zombie, and two guards beat four zombies at
  night (see the tests in [For developers](#for-developers)).
- **Its shield.** A guard with a shield blocks blows from its front, as a player's raised shield does, except for
  half a second after its own swing. Blows from the side and from behind go through, so a guard among several
  monsters still takes hits.
- **Far villages.** With Craftorio Ascension, a monster far from the world spawn has a level and is stronger. A guard
  then gets a level from the same rule (one for each 128 blocks from the spawn) and grows as a monster does: +4%
  health, +3% damage and +0.08 armour a level. Without Ascension guards have no level. The setting `[levels] mode`
  turns it on or off.
- **The pose.** A guard holds its weapon low at rest. In a fight it raises the weapon and the shield arm, and each hit
  is a swing: the arm goes up overhead, strikes down and comes back, and the body turns with it.

## Sleep, the night watch and waking on danger

![Two guards asleep in red beds side by side at night, a lantern between them, their swords put away.](docs/images/night-bed.webp)

*Guards sleep at night as villagers do.*

- **The watch.** At night a guard sleeps only when a guard on watch stands within 24 blocks of it, so each part of
  the village keeps one awake. On top of that, at most 60% of a village's guards sleep (rounded down), and at least
  one watches. The guards on watch walk the village from one villager's house to another. Who watches turns each
  night, and the choice is made again every few seconds from the guards alive: when a watcher dies or walks off, a
  sleeper near its place wakes and takes the watch. A watcher stops watching only when another stands well within
  its 24 blocks, so two guards do not trade the watch back and forth.
- **No bed.** A guard keeps no bed by day (see above). A guard that has not found a free bed a minute into the
  night does not look for one: it keeps watch, and counts as a watcher.
- **Waking.** A hostile monster within 16 blocks of a sleeping guard, or of its village, wakes the guard, and it
  goes for the nearest hostile monster. While the danger lasts, the guard cannot be put back to bed. The check runs
  twice a second, so a guard is not laid down and woken every tick.

## The cleric heals, the smith repairs

Each guard looks around on a regular round (every 4 seconds by default).

- **A cleric** within 8 blocks heals a hurt guard by 4 health, with heart particles.
- **A toolsmith, a weaponsmith or an armourer** within 8 blocks gives durability back to the guard's weapon, shield and
  armour: 25 points for each piece. No particles show.
- **Rest.** A guard that took no damage for 10 seconds heals 1 health every 4 seconds, up to its full health:
  from 4 to 24 in about 80 seconds. Nothing else stops it: not a target, its own blows, sleep or the watch. A guard
  with a level (more health) heals as much more, so it is full as soon: one with 81.6 health went from 5 to 80 in
  90 seconds.
- **Bread.** When its rest starts and it misses at least 6 health, a guard first eats a bread, as a witch drinks: it
  raises the bread to its mouth for 1.6 seconds (vanilla's horn-to-mouth arm, bobbing every 4 ticks, the shield kept
  in the other hand), with vanilla's eating sound and bread crumbs, then gets 6 health at once (more for a guard with
  a level's health) and its weapon back. A hit while it eats stops the meal, and the arm drops at once. The slow rest
  tops up the rest. It eats again 30 seconds later at the earliest, if it still misses that much. The bread is not
  taken from anywhere.
- **The weapon stays in hand.** Vanilla's villager brain can empty a villager's main hand while a player stands by
  (`ShowTradesToPlayer`, for every villager). Each tick a guard whose hand holds nothing or another item gets its
  weapon back, but while it eats.
- **Daily limits.** Each guard gets at most 12 cleric heals and 12 smith repairs for each game day. The counts of a
  day are kept in memory, so a restart gives a fresh day.

## The guard spawn egg

![The guard spawn egg](assets/armed_villagers/textures/item/guard_spawn_egg.png)

A **Guard Spawn Egg** (`armed_villagers:guard_spawn_egg`; ru "Яйцо призыва стражника", uk "Яйце виклику стражника")
is in the creative Spawn Eggs tab and comes with `/give`. It is not crafted. It works as vanilla's villager spawn
egg: on a block, on water, from a dispenser. The villager is of the biome's type and carries the guard tag, so it gets
the usual kit. It joins the nearest village; with no village near, the spot it first stands on is its home. On a
spawner it does what vanilla's egg does: an operator's egg makes the spawner spawn guards, anyone else's only plain
villagers. The art is our own (`tools/spawn-egg.py`): the guard's coat brown with iron-grey spots.

## Drops

A dead guard drops 1 or 2 bread with a chance of 0.5; a player's Looting adds 0 to its level more. Its weapon and
armour drop as vanilla's mob equipment does: each piece with a chance of 8.5%, only when a player hurt it in the last
5 seconds.

## For server owners

### Settings

The settings are in `armed_villagers.toml`, a server config for each world, and the game reads it again when it
changes. A key that is missing keeps its default; a file that does not parse is logged and the settings from before
stay. The default file is [`examples/armed_villagers.toml`](examples/armed_villagers.toml).

| Key | Default | What it does |
|---|---|---|
| `[guards] guards`, `villagers` | `1`, `3` | Guards for every `villagers` villagers of a village, rounded up. |
| `[guards] max_per_village` | `8` | The most guards a village gets; one with more keeps them, but gets no new ones. |
| `[guards] min_per_village` | `2` | The fewest guards a village with any villager gets; a village with no villagers gets none. |
| `[guards] village_radius` | `32.0` | How far a guard may be from the villagers of its village, in blocks. |
| `[guards] breed_radius` | `5.0` | A baby born this close to a guard becomes a guard. |
| `[guards] refill_seconds` | `1200` | A village that lost guards gets one new guard this often (a game day), while no monster is near. |
| `[guards] speed_bonus` | `0.0` | Extra walking speed of a guard, on top of a villager's own 0.5. |
| `[guards] chase_speed` | `0.66` | Speed multiplier while a guard runs to its target: about 4.8 blocks/s, a little faster than its other runs. |
| `[home] radius`, `margin` | `32.0`, `8.0` | The village area round its centre, and the margin outside it in which a monster still counts. |
| `[home] leash` | `48.0` | A guard never fights farther than this from home; past it, it walks back. |
| `[home] threat` | `8.0` | A monster this close to a villager is fought first, wherever it is inside the leash. |
| `[home] give_up_seconds`, `moved` | `5`, `1.5` | A guard that gets no nearer to its target for 5 s gives it up until the mob moves 1.5 blocks or attacks someone. |
| `[home] reach_above` | `2.5` | A mob in the air more than this above a guard is out of reach. |
| `[home] patrol_seconds` | `20` | How often a guard on watch at night walks to one of its villagers. `0` turns it off. |
| `[home] stuck_seconds` | `10` | A guard that comes no nearer home from outside the village, or is penned in, this long is moved home. `0` turns it off. |
| `[home] seen_range`, `view_angle` | `64.0`, `60.0` | ...but only when no player within this range looks at it or the spot (this many degrees off its look, no block between). |
| `[combat] max_health` | `24.0` | A guard's max health (a vindicator's; a villager has 20). |
| `[combat] attack_bonus` | `3.0` | Added to each blow of a sword, on top of its 5. |
| `[combat] knockback` | `0.5` | The extra push of a guard's blow. |
| `[combat] shield` | `true` | A guard with a shield blocks blows from its front. |
| `[weapons] sword`, `axe` | `0.7`, `0.3` | The shares of guards with an iron sword and with an iron axe. |
| `[weapons] axe_bonus` | `0.0` | Added to each blow of an axe, on top of its 9. |
| `[levels] mode` | `auto` | Guard levels: `auto` only with Craftorio Ascension, `distance` always, `off` never. |
| `[levels] blocks_per_level`, `min`, `max` | `128.0`, `1`, `60` | The level is `min` plus one for each 128 blocks from the world spawn, at most `max` (Ascension's rule). |
| `[levels] health_per_level`, `damage_per_level`, `armour_per_level` | `0.04`, `0.03`, `0.08` | What a level adds: a share of the health, a share of the blow, armour points (Ascension's numbers). |
| `[alert] range` | `32.0` | Guards this close to a hurt villager or a hit golem attack the attacker. `0` turns it off. |
| `[sleep] wake_radius` | `16.0` | A hostile mob this close to a sleeping guard or to its village wakes the guard. `0` turns it off. |
| `[sleep] watch_radius` | `24.0` | At night a guard sleeps only with a guard on watch this close. |
| `[sleep] max_sleeping_share` | `0.6` | At most this share of a village's guards sleep; the others watch. |
| `[armour] armoured` | `0.4` | The share of guards that wear any armour, 0 to 1. The others wear only their coat. |
| `[armour] head`, `chest`, `legs`, `feet` | `0.42`, `0.56`, `0.75`, `1.0` | For an armoured guard, the chance of each piece (vanilla's zombie on Normal); at least one is given. |
| `[armour] leather`, `chainmail`, `iron` | `0.6`, `0.25`, `0.15` | The shares of the materials of each piece; leather is dyed in the coat's colour. |
| `[enemies] hunt_species` | zombies, raiders, zoglins | The villager hunters: fought first. |
| `[enemies] near_species`, `near_villager` | skeletons, witches, spiders and more; `5.0` | Fought within this many blocks of a villager or a guard, or while they attack. |
| `[enemies] never_species` | creeper, iron and snow golems | Never fought. Any other mob is fought only while it attacks someone of the village. |
| `[enemies] creeper_avoid` | `6.0` | A guard this near a creeper steps back from it. `0` turns it off. |
| `[healing] interval_seconds` | `4` | Seconds between two care rounds of a guard. |
| `[healing] cleric_range`, `cleric_heal` | `8.0`, `4.0` | A cleric's reach in blocks and the health it gives. |
| `[healing] cleric_heals_per_day` | `12` | The most heals one guard gets from clerics in a game day. |
| `[healing] smith_range`, `smith_repair` | `8.0`, `25` | A smith's reach in blocks and the durability it gives each piece. |
| `[healing] smith_repairs_per_day` | `12` | The most repairs one guard gets from smiths in a game day. |
| `[healing] rest_after_seconds`, `rest_heal`, `rest_interval_seconds` | `10`, `1.0`, `4` | A guard that took no damage for 10 s heals 1 every 4 s (more with a level's health). |
| `[healing] eat_heal`, `eat_cooldown_seconds` | `6.0`, `30` | A guard missing this much when its rest starts eats a bread for it. `0` turns eating off. |
| `[drops] bread_chance`, `bread_max` | `0.5`, `2` | A dead guard drops 1 to 2 bread with this chance; Looting adds more. |

Each key is explained in the comments of the example file.

## Compatibility and performance

- **Game:** Horizon for Minecraft Java Edition 26.3 with the kept-models calls and `draw.model_frame()`: today
  Craftorio's Horizon build; upstream Horizon once both pull requests are in (see [Installation](#installation)). The mod is needed on the server and on the client.
- **Needs:** nothing else. It works on its own; it uses no other mod. With Craftorio Ascension loaded, guards get
  levels as its monsters do (`[levels] mode`).
- **Other mods:** a guard is a vanilla villager of the world, marked with a tag, so other mods see a villager.
- **Performance:** the guard's model is kept by the game and drawn by handle, so a guard costs little more than a
  villager. Measured on an Apple M3 Pro (Metal, 960 x 540, release build, six benches of ten seconds), with twenty
  guards in view against twenty plain villagers in view, the render thread's `prepare` phase (where a mod's entity layer
  runs) took about **3.5 to 3.8 ms** more: 6.8 ms against 3.0 ms on the last run, on a machine that was busy with other
  work (3.55 ms on an idle one). Without the kept-models calls the same look cost about 27 ms. That bench drew the
  clothing within 32 blocks; it is drawn within 48 blocks now (the owner, 2026-12-08: past that the details are not
  seen), so a crowd of guards between 32 and 48 blocks costs a little more than the bench says. A guard farther than
  48 blocks is cheaper still.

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
- **The art**: the coats are sampled from the owner's own reference pictures, which he made.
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
- Keeping to the village was tested in game (2026-12-08, the pack's client with Ascension, a snowy igloo village and a
  test village of six villagers), against the build before the change:

  | Test | Before | After |
  |---|---|---|
  | A zombie 50 blocks from the village: the farthest a guard went from home | 60.2 blocks | 33.5 (test village: 16.3) |
  | A zombie led off to 90 blocks | guards followed to 90, still 86 to 95 out 30 s later | at most 38, back at 8 in 30 s |
  | A zombie in the village beside a villager | not killed in 60 s, the villager died | killed in 7 s, the villager lived |
  | A zombie across a water channel | (the old guard did not go for it) | stopped at the bank, gave up, walked back |
  | A zombie on a pillar | guard stood under it | gave it up, 16 blocks off |
  | A phantom above the village | guard stood under it | left alone, 18 blocks off |
  | Chase speed (zombie 2.4, a guard walking home 4.3, a villager in panic 4.1 blocks/s) | 6.7 blocks/s | 4.8 blocks/s |
  | Rest from 6 health | 20 after 120 s | 28.8 (full) after 90 s |
  | Night: one watcher killed | 7 asleep, nobody awake after | a sleeper woke to watch |
  | Five nights with a wave of zombies (5 before, 6 after) | 35 of 35 guards alive at dawn | 15 of 15 alive |
  | A pen of 3 beds, 2 farmers with bread and a guard, by day | the guard keeps a bed all day; a baby came all the same (this engine's breeding did not wait on the guard's claim) | the guard holds no bed (0 of 20 looks); a baby came |
  | A new village of 6 farmers / 24 farmers / 2 farmers and a nitwit | - | 2 guards spawned / 6 (the cap) / the nitwit armed; no farmer ever armed |
  | A village whose villagers are all dead | - | no guard comes back |
  | All guards of the village killed, `refill_seconds = 30` | all back on the next tick | back one by one; none while a zombie stood at the bell |

- The changes are planned in `openspec/changes/`; credits and licences are in [`NOTICE.md`](NOTICE.md).
