//! The file written when there is none: every setting with its default and what it means. The repository has it
//! as `examples/armed_villagers.toml` too (a test keeps the two the same; the mod package can not hold that file).

pub const DEFAULT: &str = r#"# Armed Villagers: guards for every village. The game reads this file again when it changes. A key that is
# missing keeps its default; a file that does not parse keeps the settings from before.

[guards]
# one guard for every `villagers` villagers of a village, rounded up: 1 and 3 give 2 guards for 4 villagers
guards = 1
villagers = 3
# how far a guard may be from the villagers of its village, in blocks
village_radius = 32.0
# a baby born this close to a guard becomes a guard when it grows up, in blocks
breed_radius = 5.0
# extra walking speed of a guard, added to a villager's own 0.5; 0 walks at a villager's pace
speed_bonus = 0.0
# the speed multiplier while a guard runs to its target: 0.5 x 0.9 = 0.45, about twice a zombie's 0.23 (a
# vindicator's is 0.35); a guard runs only while it has a target
chase_speed = 0.9

[combat]
# a guard's max health: a vindicator's 24 (a villager's is 20)
max_health = 24.0
# added to each blow of a guard, on top of its iron sword's 5 (a villager has no attack damage of its own): a blow
# of 8 kills a zombie in three hits, as a vindicator's axe does in two
attack_bonus = 3.0
# the extra push of a guard's blow (a villager's is 0, a ravager's 1.5)
knockback = 0.5
# a guard with a shield blocks blows from its front, except for half a second after its own swing
shield = true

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

[alert]
# when a villager is hurt by a mob or a player, the guards of its village within this many blocks of it attack
# the attacker (0 turns it off)
range = 32.0

[sleep]
# guards sleep at night as villagers do. A hostile mob (the list below) within this many blocks of a sleeping
# guard or of its village wakes the guard and keeps it awake, and it goes to fight (0 turns it off)
wake_radius = 16.0

[armour]
# the share of guards that wear any armour, 0 to 1; the others wear only their clothing
armoured = 0.4
# for an armoured guard, the chance of each piece (vanilla's zombie on Normal); a guard gets at least one. The set is
# chosen once for each guard and kept: lost pieces come back, missing ones are never added
head = 0.42
chest = 0.56
legs = 0.75
feet = 1.0

[enemies]
# the species a guard hunts without being hit first (creepers are left out on purpose)
hostile_species = [
  "minecraft:zombie",
  "minecraft:husk",
  "minecraft:zombie_villager",
  "minecraft:skeleton",
  "minecraft:stray",
  "minecraft:wither_skeleton",
  "minecraft:spider",
  "minecraft:cave_spider",
  "minecraft:enderman",
  "minecraft:witch",
  "minecraft:vindicator",
  "minecraft:evoker",
  "minecraft:pillager",
  "minecraft:ravager",
  "minecraft:zoglin",
  "minecraft:piglin",
  "minecraft:piglin_brute",
  "minecraft:drowned",
  "minecraft:phantom",
  "minecraft:slime",
]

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
# a guard out of combat (not hurt) for this many seconds heals on its own
rest_after_seconds = 30
rest_heal = 1.0
# seconds between two rests heals
rest_interval_seconds = 10
"#;
