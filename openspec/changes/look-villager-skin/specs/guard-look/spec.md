## MODIFIED Requirements

### Requirement: The guard's texture follows its villager type

The guard model SHALL be laid out on the vanilla villager's 64 x 64 texture layout and drawn in three passes, in
this order: the vanilla texture `entity/villager/villager`; the vanilla type layer `entity/villager/type/<type>`
of the guard's villager type (plains, desert, jungle, savanna, snow, swamp, taiga); and our clothing layer
`armed_villagers:entity/guard/clothing_<colour>` in the uniform colour of the guard's village. A type with no vanilla texture SHALL use the plains type layer. Vanilla
textures SHALL be referenced by name and never copied into the mod. A later pass SHALL show over an earlier one
where its texels are opaque, with no flicker.

#### Scenario: A desert guard

- **WHEN** a guard's villager type is `minecraft:desert`
- **THEN** it shows the vanilla villager skin, the desert robe and hood, and our clothing over them

#### Scenario: A village's uniform

- **WHEN** a village has several guards
- **THEN** they all wear clothing of one colour from the config's `[look] uniforms` (blue, red, green, brown,
  black by default), chosen from the village's place, so it stays the same across restarts; other villages may
  wear other colours

#### Scenario: A villager type of another mod

- **WHEN** a guard's villager type has no vanilla texture
- **THEN** it is drawn with the plains type layer

#### Scenario: A resource pack changes villagers

- **WHEN** a resource pack replaces the vanilla villager textures
- **THEN** guards show the pack's villager skin and robes under our clothing

#### Scenario: No flicker between passes

- **WHEN** a player walks around a guard up close
- **THEN** the clothing stays over the robe and the robe over the skin, with no flicker

### Requirement: The guard's armour and items are shown

The guard SHALL show each armour piece it wears, fitted to the guard model, with the piece's own armour texture,
its dye and its enchantment glint, with no flicker against the body or the robe. Shoulder pads SHALL show, from
the clothing texture, when the chest slot is empty. The items in its main hand and off hand SHALL be drawn in its
hands. A quiver SHALL show, from the clothing texture, while the main hand holds a bow or a crossbow.

#### Scenario: An armed guard

- **WHEN** a guard wears iron armour and holds an iron sword and a shield
- **THEN** the iron armour is drawn on the guard model over the robe, the sword in its right hand and the shield in
  its left

#### Scenario: An enchanted piece

- **WHEN** a guard wears an enchanted helmet
- **THEN** the helmet shows the enchantment glint

#### Scenario: No chestplate

- **WHEN** a guard wears no chestplate
- **THEN** its shoulder pads are drawn with the clothing texture

### Requirement: The look's cost is bounded

The guard's body and armour SHALL be drawn by kept-model handles, not by sending part trees each frame. With 20
guards in view, the look SHALL add at most 1 ms to the client's frame time on the owner's kind of machine, against
the same scene with 20 plain villagers. The cost SHALL be measured before the engine change, after it with the old
look, and after the three-pass look.

#### Scenario: Measured in steps

- **WHEN** the engine change and the new look are done
- **THEN** a table of the four runs (old engine, new engine with the old mod file, old look by handle, new look) is
  reported with the frame times of 20 guards and 20 plain villagers

#### Scenario: A kept model is refused

- **WHEN** the game refuses to keep a guard model
- **THEN** the mod logs it once and draws the guard by sending its tree, so the look stays

### Requirement: Copied art is listed

No art of the original Guard Villagers and no vanilla texture SHALL be in the mod's assets.
`docs/replace-before-public.md` SHALL say that no copied art is left. Our clothing texture SHALL come with a layout
description and a template generated from the model, so an artist can draw it.

#### Scenario: The assets hold only our art

- **WHEN** the package is built
- **THEN** `assets/armed_villagers/textures/entity/guard/` holds only `clothing_<colour>.png`, one for each colour, and
  `docs/replace-before-public.md` lists nothing

#### Scenario: The template matches the model

- **WHEN** the model's boxes change and `make clothing-art` runs
- **THEN** the template shows every face of every box at the place the model reads it
