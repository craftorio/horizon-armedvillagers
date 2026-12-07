## ADDED Requirements

### Requirement: The archers mod is a separate server package

`armed_villagers_archers` SHALL be a wasm mod with side `server`, in its own repository, with no dependency on
`armed_villagers` in its manifest. It SHALL find guards only by the base mod's tags (`armed_villagers:guard`, the
village key tags `gv:p:`, `gv:q:`, `gv:r:`) and mark its archers with `armed_villagers:archer`.

#### Scenario: Both mods on our engine

- **WHEN** a server runs both mods on an engine with `mob_add_ranged_goal`
- **THEN** both load, and some guards become archers

#### Scenario: An engine without the call

- **WHEN** the server's engine has no `mob_add_ranged_goal`
- **THEN** only the archers mod is refused, and the base mod runs with swordsmen

#### Scenario: The archers mod alone

- **WHEN** the archers mod runs without the base mod
- **THEN** it finds no guards, changes nothing, and logs no error

#### Scenario: Players need not install it

- **WHEN** a player without the archers mod joins a server that has it
- **THEN** the join is not refused

### Requirement: A share of each village's guards are archers

Every 20 level ticks the mod SHALL make archers of `round(guards × share)` guards in each village (by the base
mod's village key), picking guards without a shield first, then the lowest entity id. With too many archers (a
lower share), the newest picks SHALL go back to swordsmen. A guard without a village key SHALL wait. A share of
`bow_share` of new archers SHALL get a bow, the others a crossbow.

#### Scenario: A village with three guards

- **WHEN** a village has three guards and `share` is 0.34
- **THEN** one of them becomes an archer

#### Scenario: A village with one guard

- **WHEN** a village has one guard
- **THEN** it has no archer

#### Scenario: The share is lowered

- **WHEN** the config's `share` goes from 0.34 to 0
- **THEN** every archer loses its tag, its ranged goal and its ranged weapon, and the base mod gives it a sword

### Requirement: An archer is armed once

For each archer the mod SHALL put in place only what is missing: the archer tag, its weapon in the main hand (in
place of the sword), an empty off hand (no shield), and one ranged goal at priority 0 with friends villagers, iron
golems and (with `friends_players`) players. It SHALL read the tags, items and `goals()` back before each write,
so a reload, a chunk load or a config reload never adds a second goal or a second weapon.

#### Scenario: A loaded world

- **WHEN** a world with archers is saved and loaded again
- **THEN** each archer has its weapon, no shield and exactly one ranged goal, and shoots

#### Scenario: Many sweeps

- **WHEN** an archer is seen by a hundred sweeps in a row
- **THEN** it still has one ranged goal

### Requirement: An archer's arrows pass through friends

With `pass_through` on, when an arrow whose owner is an archer meets a `minecraft:villager` or a
`minecraft:iron_golem`, the mod SHALL cancel the impact, so the arrow flies on and the villager or golem takes no
damage.

#### Scenario: A stray arrow

- **WHEN** an archer's arrow strays into a villager on its way to a zombie
- **THEN** the villager is not hurt, the arrow flies on, and no guard turns on the archer

#### Scenario: A player in the way

- **WHEN** an archer's arrow strays into a player
- **THEN** the player is hit, as by any mob's arrow

### Requirement: The archers mod has a server config

The mod SHALL read `armed_villagers_archers.toml` (server, per world) with `share`, `bow_share`, `speed`,
`crossbow_radius`, `bow_radius`, `bow_interval`, `friends_players` and `pass_through`. A missing key SHALL keep
its default; a file that does not parse SHALL be logged and the settings from before SHALL stay.

#### Scenario: A bad file

- **WHEN** the config file holds a value that does not parse
- **THEN** the server log names the file and the settings from before stay
