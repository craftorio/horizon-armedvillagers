## ADDED Requirements

### Requirement: A mod can give a mob a ranged attack goal

Our Horizon fork SHALL offer a host call `mob_add_ranged_goal(mob, priority, goal)` (on a handle,
`mob.add_ranged_goal(host, priority, &goal)`) that adds to the mob's goal selector the engine's crossbow goal
(`RangedGoal::Crossbow { speed, radius, friends }`) or bow goal (`RangedGoal::Bow { speed, interval, radius,
friends }`), with vanilla's constructor parameters. The call SHALL work for native and wasm mods alike.

#### Scenario: A villager gets a crossbow goal

- **WHEN** a server mod adds `RangedGoal::Crossbow` to a villager that holds a crossbow and has a target
- **THEN** the villager charges the crossbow, waits, and shoots an arrow at the target, as a pillager does

#### Scenario: A villager gets a bow goal

- **WHEN** a server mod adds `RangedGoal::Bow` to a villager that holds a bow and has a target
- **THEN** the villager draws the bow and shoots, strafing in range as a skeleton does, with the player's bow sound

#### Scenario: A wasm mod and a native mod both use it

- **WHEN** a wasm mod and a native mod each add a ranged goal to a mob on the same engine
- **THEN** both calls succeed and both mobs shoot

### Requirement: Bad input is refused

The call SHALL return false and add nothing for a stale or unavailable mob, a client, the dragon, a mob that is not
a pathfinder mob, a speed or radius that is not finite or is negative, a negative interval, and an empty or unknown
species list in `friends`.

#### Scenario: Bad numbers are refused

- **WHEN** a mod adds a ranged goal with a NaN speed, a negative radius, a negative interval or an unknown species
- **THEN** the call returns false and the mob's goals do not change

### Requirement: The goals can be read and removed by id

`goals()` SHALL list the crossbow goal as `ranged_crossbow_attack` and the bow goal as `ranged_bow_attack`, also
for vanilla mobs that have them (a pillager, a piglin). `remove_goal` with one of these ids SHALL remove every goal
of that kind.

#### Scenario: A mod reads its goal back

- **WHEN** a mod has added a crossbow goal to a mob and reads `goals()`
- **THEN** the list holds one entry with id `ranged_crossbow_attack` and the priority given

#### Scenario: A mod removes its goal

- **WHEN** a mod calls `remove_goal` with `ranged_bow_attack` on a mob with a bow goal
- **THEN** the goal is stopped and removed, and the count 1 comes back

### Requirement: No shot through a friend

A ranged goal given with a non-empty `friends` list SHALL NOT shoot while the line from where the arrow starts to
the middle of the target's box meets the box, grown by 0.3, of a living friend that is not the shooter and not the
target. A friend is a mob of a species in the list, or, with `MobFilter::Player` in the list, the player the mob's
tick sees.

#### Scenario: A villager walks into the line

- **WHEN** a guard with a charged crossbow aims at a zombie and a villager stands on the line between them
- **THEN** the guard does not shoot

#### Scenario: A friend behind the target

- **WHEN** an iron golem stands behind the zombie the guard aims at
- **THEN** the guard shoots

#### Scenario: The target is a player

- **WHEN** a guard's target is a player and `friends` lists `MobFilter::Player`
- **THEN** that player does not block the shot

### Requirement: A blocked archer holds the shot and steps aside

While its line is blocked, a ranged goal SHALL keep its shot ready (the crossbow charged, the bow drawn), SHALL
step sideways, and SHALL shoot as soon as the line is clear.

#### Scenario: The villager moves away

- **WHEN** a guard holds a charged crossbow because a villager is in its line, and the villager walks away
- **THEN** the guard shoots without charging again

#### Scenario: Both stand still

- **WHEN** a guard and the villager in its line both stand still
- **THEN** the guard steps sideways until the line is clear, and then shoots

### Requirement: Old calls and vanilla mobs do not change

The change SHALL NOT change `GoalSpec`, `MobFilter`, `add_goal`, `add_target_goal` or any other existing call: the
core layout hash and every existing call's layout hash (`call_layouts`) SHALL be the same as at `45808d0`. A mob
whose goals the call did not make (a pillager, a piglin, a skeleton) SHALL shoot as before.

#### Scenario: The layout compare

- **WHEN** the `wire_layouts` output of `45808d0` and of the new commit are compared
- **THEN** they differ only in the call count and one new call, `mob_add_ranged_goal`

#### Scenario: An old wasm mod loads

- **WHEN** a wasm mod built against `45808d0` loads on the new engine
- **THEN** it loads and runs as before

#### Scenario: A mod that imports the call on an older engine

- **WHEN** a wasm mod that imports `mob_add_ranged_goal` loads on an engine without it
- **THEN** only that mod is refused, and the refusal names the missing call

### Requirement: The change is documented and tested as upstream expects

The fork's commit SHALL document the call in the mod API notes and the modding book, SHALL carry unit tests for
the line check and the goals, and SHALL list its daily tests in a row file under `tools/ci/ignored-tests/`.

#### Scenario: The daily test row

- **WHEN** `tools/ci/check_ignored_test_rows.py` runs on the commit
- **THEN** it passes, and the row names each new daily test
