//! The file written when there is none: every setting with its default and what it means. The repository has it
//! as `examples/armed_villagers.toml` too (a test keeps the two the same; the mod package can not hold that file).

pub const DEFAULT: &str = r#"# Armed Villagers: guards for every village. The game reads this file again when it changes. A key that is
# missing keeps its default; a file that does not parse keeps the settings from before.

[guards]
# one guard for every `villagers` villagers of a village, rounded up: 1 and 3 give 2 guards for 4 villagers
guards = 1
villagers = 3
# the most guards a village gets, whatever its size; a village with more keeps them but gets no new ones
max_per_village = 8
# the fewest guards a village with any villager gets (a village with no villagers gets none; the most wins)
min_per_village = 2
# how far a guard may be from the villagers of its village, in blocks
village_radius = 32.0
# a baby born this close to a guard becomes a guard when it grows up, in blocks
breed_radius = 5.0
# a village met for the first time gets all its guards at once. A village that lost guards gets one new guard each
# refill_seconds (1200: one game day), only while no hostile mob is near; it steps out where a villager stands
refill_seconds = 1200
# extra walking speed of a guard, added to a villager's own 0.5; 0 walks at a villager's pace
speed_bonus = 0.0
# the speed multiplier while a guard runs to its target; 0.66 runs about 4.8 blocks a second, a little faster than
# its other runs (4.3 walking home or on watch, a villager's panic 4.1; a zombie walks 2.4)
chase_speed = 0.66

[combat]
# a guard's max health: a vindicator's 24 (a villager's is 20)
max_health = 24.0
# added to each blow of a guard with a sword, on top of the iron sword's 5 (a villager has no attack damage of its
# own): a blow of 8 kills a zombie in three hits, as a vindicator's axe does in two
attack_bonus = 3.0
# the extra push of a guard's blow (a villager's is 0, a ravager's 1.5)
knockback = 0.5
# a guard with a shield blocks blows from its front, except for half a second after its own swing
shield = true

[weapons]
# the weapon of a guard, by these shares: an iron sword or an iron axe. Chosen once for each guard and kept
sword = 0.7
axe = 0.3
# added to each blow of a guard with an axe, instead of attack_bonus: the iron axe's own 9 is already a little more
# than a sword's 5 + 3, and a guard strikes as often with either
axe_bonus = 0.0

[levels]
# guards of a far village are stronger, as Craftorio Ascension makes far hostile mobs stronger. "auto": only when
# Craftorio Ascension is loaded; "distance": always; "off": never
mode = "auto"
# the level is min + one for each this many blocks from the world spawn, at most max (Ascension's distance rule)
blocks_per_level = 128.0
min = 1
max = 60
# what each level adds, as Ascension adds to a hostile mob: a share of the max health, a share of the blow, and
# armour points
health_per_level = 0.04
damage_per_level = 0.03
armour_per_level = 0.08

[home]
# a guard's home is the centre of its village (the middle of where its villagers stand). It fights a hostile mob
# within radius + margin blocks of home, one that attacks a villager or a guard, or one within `threat` blocks of a
# villager; never one farther than `leash` blocks from home. A guard past the leash drops its target and walks back
# until it is within half the radius. An idle guard outside the radius walks back in
radius = 32.0
margin = 8.0
leash = 48.0
threat = 8.0
# a guard that does not get nearer to its target for this many seconds (across water, on a pillar, in a hole) gives
# it up and passes it over until the mob moves `moved` blocks from where it stood or attacks a villager or a guard
give_up_seconds = 5
moved = 1.5
# a mob in the air more than this many blocks above a guard is out of reach of its sword
reach_above = 2.5
# a guard on watch at night walks to one of its village's people this often, in seconds (0 turns it off); by day
# an idle guard lives as a villager does and is only kept inside the village
patrol_seconds = 20
# a guard that cannot get where it should is moved to an open spot near the village centre after this long (0 turns
# it off): outside the village (radius and margin), not fighting, it came no nearer home; or, anywhere, it is penned
# in (a fenced farm, a pit). Never asleep, riding or on a lead
stuck_seconds = 10
# ...but only when no player within seen_range blocks looks at the guard or the spot (less than view_angle degrees
# off its look, no block between) and none stands within 4 blocks, so nobody sees it pop away; otherwise it waits
seen_range = 64.0
view_angle = 60.0

[alert]
# when a villager is hurt by a mob or a player, the guards of its village within this many blocks of it attack
# the attacker (0 turns it off)
range = 32.0

[sleep]
# guards sleep at night as villagers do. A hostile mob (the list below) within this many blocks of a sleeping
# guard or of its village wakes the guard and keeps it awake, and it goes to fight (0 turns it off)
wake_radius = 16.0
# at night a guard sleeps only when a guard on watch stands within watch_radius blocks of it, so each part of the
# village keeps a guard awake; and at most max_sleeping_share of a village's guards sleep, rounded down (at least
# one watches). The watchers patrol the village; who watches turns each night
watch_radius = 24.0
max_sleeping_share = 0.6

[armour]
# the share of guards that wear any armour, 0 to 1; the others wear only their clothing
armoured = 0.4
# for an armoured guard, the chance of each piece (vanilla's zombie on Normal); a guard gets at least one. The set is
# chosen once for each guard and kept: lost pieces come back, missing ones are never added
head = 0.42
chest = 0.56
legs = 0.75
feet = 1.0
# what each piece is made of, by these shares: leather dyed in the colour of the guard's coat, chainmail or iron.
# The material of each piece is chosen once for each guard and kept
leather = 0.6
chainmail = 0.25
iron = 0.15

[enemies]
# the species a guard fights first, without waiting to be hit: the ones that hunt villagers in vanilla (the zombies,
# and the raiders)
hunt_species = [
  "minecraft:zombie",
  "minecraft:husk",
  "minecraft:drowned",
  "minecraft:zombie_villager",
  "minecraft:pillager",
  "minecraft:vindicator",
  "minecraft:evoker",
  "minecraft:illusioner",
  "minecraft:ravager",
  "minecraft:vex",
  "minecraft:zoglin",
]
# the hostile species that do not hunt villagers: a guard fights one when it comes within `near_villager` blocks of
# a villager or a guard, or while it attacks a villager, a guard or a player near the village
near_species = [
  "minecraft:skeleton",
  "minecraft:stray",
  "minecraft:bogged",
  "minecraft:wither_skeleton",
  "minecraft:witch",
  "minecraft:slime",
  "minecraft:magma_cube",
  "minecraft:silverfish",
  "minecraft:endermite",
  "minecraft:spider",
  "minecraft:cave_spider",
  "minecraft:piglin_brute",
  "minecraft:hoglin",
  "minecraft:blaze",
  "minecraft:breeze",
]
near_villager = 5.0
# the species a guard never fights: a creeper would blow up in the village (guards keep `creeper_avoid` blocks away
# from one), and the golems are on its side. Any other mob (endermen, wolves, piglins, the mobs of other mods) is
# fought only while it attacks a villager, a guard or a player near the village
never_species = [
  "minecraft:creeper",
  "minecraft:iron_golem",
  "minecraft:snow_golem",
]
# a guard this near a creeper steps back from it, in a fight too, and runs when it is about to blow up (0 turns it off)
creeper_avoid = 6.0

[healing]
# seconds between two care rounds (a cleric's heal, a smith's repair)
interval_seconds = 4
# a cleric villager this close (blocks) heals a hurt guard, with heart particles
cleric_range = 8.0
cleric_heal = 4.0
# the most heals one guard gets from clerics in one game day
cleric_heals_per_day = 12
# a toolsmith, weaponsmith or armourer this close repairs the guard's sword, shield and armour
smith_range = 8.0
smith_repair = 25
# the most repairs one guard gets from smiths in one game day
smith_repairs_per_day = 12
# a guard out of combat (no target, and not hurt) for this many seconds heals on its own, rest_heal health each
# rest_interval_seconds, until it is full: from 4 to 24 health in about 80 seconds
rest_after_seconds = 10
rest_heal = 1.0
rest_interval_seconds = 4
# when its rest starts and it misses at least eat_heal health, a guard first eats a bread (1.6 s; infinite bread),
# healing eat_heal at once (more for a guard with a level's health); damage while it eats stops it. Not again for
# eat_cooldown_seconds. 0 turns eating off
eat_heal = 6.0
eat_cooldown_seconds = 30

[drops]
# a dead guard drops 1 to bread_max bread with this chance; a player's Looting adds 0 to its level more
bread_chance = 0.5
bread_max = 2
"#;
