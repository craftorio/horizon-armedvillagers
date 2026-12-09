## ADDED Requirements

### Requirement: Clients see a guard eat

The server SHALL carry a guard's meal state (none, eating, stopped) in the guard's synced mark. A client SHALL draw
an eating guard with the arm that holds the bread raised to its mouth, the arm and the head bobbing every 4 ticks,
and the other hand keeping its shield. The pose SHALL blend back when the meal ends and SHALL end at once when a
hit stops the meal.

#### Scenario: A hurt guard eats

- **WHEN** a guard starts a meal
- **THEN** the clients that see it draw the bread at its mouth, with a bob every 4 ticks

#### Scenario: The meal ends

- **WHEN** the meal is done
- **THEN** the arm goes back to the weapon pose over a few ticks

#### Scenario: A hit stops the meal

- **WHEN** a guard is hurt while it eats
- **THEN** the eating pose ends on the next frame, with no blend

### Requirement: An eating guard makes crumbs and the eating sound

The server SHALL play `minecraft:entity.generic.eat` at an eating guard every 4 ticks after the first 7 ticks of the
meal and once when the meal is done, with vanilla's volume (0.5 or 1) and pitch (`1 + (r1 - r2) * 0.2`). Each client
that sees the guard SHALL add `minecraft:item` particles of the bread at its mouth on the same beats: 5 on each beat
and 16 when the meal is done.

#### Scenario: Crumbs and sound during a meal

- **WHEN** a guard eats for its full 32 ticks
- **THEN** the sound plays and crumbs fly at ticks 8, 12, 16, 20, 24 and 28 of the meal, and once more at its end

### Requirement: A walking guard opens doors

The mod SHALL open a shut wooden or copper door just ahead of a guard it walks, and SHALL close a door it opened
once the guard is through it. An iron door SHALL stay shut.

#### Scenario: A guard sent home through a closed door

- **WHEN** a guard walks home and its way passes a closed oak door
- **THEN** the door opens as it comes, and the stuck rule does not move the guard

### Requirement: Every village with villagers has two to eight guards

A village SHALL get `ceil(villagers * guards / villagers_per)` guards, at least `min_per_village` (2) and at most
`max_per_village` (8). A village with no living villagers SHALL get none.

#### Scenario: A lone villager

- **WHEN** a village has one living villager and no guards
- **THEN** it gets two guards, and its only villager is not armed
