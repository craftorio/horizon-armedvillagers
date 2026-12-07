## ADDED Requirements

### Requirement: Guards are marked for clients

The server SHALL keep a synced entity attachment `armed_villagers:guard_look` on every guard, holding the guard's
villager type, whether it is aggressive, and a counter of the hits it landed. The server SHALL write the
attachment only when its value changes. Villagers that are not guards SHALL have no such attachment.

#### Scenario: A new guard is marked

- **WHEN** the mod turns a villager into a guard
- **THEN** the guard carries the attachment with its villager type, and every client that sees it receives it

#### Scenario: A guard from before this change is marked

- **WHEN** a world saved before this change loads and a guard with the guard tag but no attachment is seen
- **THEN** the server adds the attachment on that level tick

#### Scenario: A player comes near later

- **WHEN** a player joins or walks up to a guard that was marked while the player was away
- **THEN** the player's client receives the attachment and draws the guard's look

#### Scenario: No sync each tick

- **WHEN** a guard's type, aggression and hit count do not change during a level tick
- **THEN** the server writes nothing to the attachment

### Requirement: A guard is drawn with the guard model in place of the villager

On the client, every adult villager that carries the attachment SHALL be drawn with the guard model (a humanoid
body, a villager head with a nose and hat, arms at the sides, legs) instead of the villager model. The villager's
own parts, its type, profession and level layers, and its crossed-arms held item SHALL NOT be drawn. The guard's
shadow, name tag, flames and leash SHALL stay. Plain villagers, babies, zombie villagers and wandering traders SHALL
look as in vanilla.

#### Scenario: A guard among villagers

- **WHEN** a player looks at a village with guards and farmers
- **THEN** the guards show the guard model and the farmers show the villager model

#### Scenario: A named guard

- **WHEN** a guard has a custom name
- **THEN** its name tag and its shadow are drawn as for any villager

#### Scenario: The look is turned off

- **WHEN** the client config has `[look] enabled = false`
- **THEN** guards are drawn as plain villagers, as before this change

### Requirement: The guard's texture follows its villager type

The guard model SHALL be drawn with the base guard texture and the texture of the guard's villager type (plains,
desert, jungle, savanna, snow, swamp, taiga). A type with no texture SHALL use the plains texture.

#### Scenario: A desert guard

- **WHEN** a guard's villager type is `minecraft:desert`
- **THEN** it is drawn with the desert guard texture

#### Scenario: A villager type of another mod

- **WHEN** a guard's villager type has no guard texture
- **THEN** it is drawn with the plains guard texture

### Requirement: The guard moves as a humanoid

The guard model SHALL be posed each frame from the guard's render state: the head turn and pitch, the walk cycle
of arms and legs, a small idle sway, the arm forward with an item in that hand, the death tilt, the hurt flash, and
lying in a bed while asleep. While the guard is aggressive and holds a melee weapon and is not swinging, its main
arm SHALL be raised. When the guard lands a hit, its main arm SHALL swing; the swing MAY start up to two ticks late
but SHALL always play from its start.

#### Scenario: A walking guard

- **WHEN** a guard walks
- **THEN** its legs swing in opposite phase and its arms swing opposite to the legs

#### Scenario: A guard in a fight

- **WHEN** a guard chases a zombie with a sword
- **THEN** it holds the sword raised, and it swings the sword each time it hits

#### Scenario: A dying guard

- **WHEN** a guard dies
- **THEN** the guard model tips over as a dying mob does

#### Scenario: A guard asleep

- **WHEN** a guard sleeps in a bed
- **THEN** it lies in the bed, as a sleeping villager does

### Requirement: The guard's armour and items are shown

The guard SHALL show each armour piece it wears, fitted to the guard model, with the piece's own armour texture,
its dye and its enchantment glint. Shoulder pads SHALL show when the chest slot is empty. The items in its main hand
and off hand SHALL be drawn in its hands. A quiver SHALL show while the main hand holds a bow or a crossbow.

#### Scenario: An armed guard

- **WHEN** a guard wears iron armour and holds an iron sword and a shield
- **THEN** the iron armour is drawn on the guard model, the sword in its right hand and the shield in its left

#### Scenario: An enchanted piece

- **WHEN** a guard wears an enchanted helmet
- **THEN** the helmet shows the enchantment glint

#### Scenario: No chestplate

- **WHEN** a guard wears no chestplate
- **THEN** its shoulder pads are drawn

### Requirement: The look's cost is bounded

With 20 guards in view, the look SHALL add at most 1 ms to the client's frame time on the owner's kind of machine,
measured with the look on and off in the same scene. A client SHALL be able to turn the look off.

#### Scenario: Measured before the full work

- **WHEN** the guard model, armour and items are drawn for the first time (the spike)
- **THEN** the frame time with 0, 10, 20 and 40 guards in view is measured and reported, with the look on and off

### Requirement: Copied art is listed

Every file copied from the original Guard Villagers assets SHALL be listed in `docs/replace-before-public.md` with
its original path. Only the guard textures SHALL be copied; no lang file, loot table or other asset of the original.
The original's model code SHALL be credited in `NOTICE.md`.

#### Scenario: The list matches the assets

- **WHEN** the package is built
- **THEN** every copied texture in `assets/armed_villagers/textures/entity/guard/` has a line in
  `docs/replace-before-public.md`
