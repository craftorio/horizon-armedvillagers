## ADDED Requirements

### Requirement: A client mod can keep a model in the game

Our Horizon fork SHALL offer `ClientHost::keep_model(id, part)`: the game keeps a copy of the `ModelPart` tree
`part` under `id`, owned by the calling mod, and answers a `KeptModel` handle with the tree's part count. Keeping
the same id again SHALL replace the tree and answer the same handle. `ClientHost::free_model(id)` SHALL free it; a
freed handle SHALL never be answered again in the same session. The calls SHALL work for native and wasm mods
alike.

#### Scenario: A layer keeps its tree once

- **WHEN** a wasm mod keeps its tree in `client_tick_post` and stores the handle
- **THEN** the call succeeds and the handle draws the tree in later frames

#### Scenario: A tree is replaced

- **WHEN** a mod keeps a second tree under an id it used before
- **THEN** the answer is the same handle, and draws by it show the second tree

#### Scenario: A freed model

- **WHEN** a mod frees a kept model and then draws by its old handle
- **THEN** the draw answers false and draws nothing

### Requirement: A kept model draws by handle with poses

`BlockEntityDrawContext::kept_model(model, parts, sprite, tint)` SHALL draw the kept tree as `model_part` draws
the same tree: the same quads, sprite lookup, tint, glint, light and model frame. Each `PartOverride` SHALL give
one part, by its index from `ModelPart::part_index`, a pose and a visible flag for this draw only; the kept tree
SHALL not change. Parts not listed SHALL draw as kept.

#### Scenario: The same picture as model_part

- **WHEN** a tree is kept and drawn with no overrides, and the same tree is drawn with `model_part`
- **THEN** both draws give exactly the same vertices

#### Scenario: Poses for one draw only

- **WHEN** a mod draws one kept tree for two mobs with different arm poses in the same frame
- **THEN** each mob shows its own arm pose, and the kept tree keeps its first pose

#### Scenario: A hidden part

- **WHEN** an override sets a part's visible flag to false
- **THEN** that part and its children are not drawn in that draw

### Requirement: A kept model lasts through reloads

A kept model SHALL last until `free_model` or the end of the game: a resource reload, a new renderer, and leaving
or joining a world SHALL not remove it. The sprite SHALL be looked up by name at each draw.

#### Scenario: A resource reload

- **WHEN** the player reloads resources (F3+T) while guards are in view
- **THEN** the kept models draw the same vertices after the reload, with the reloaded textures

### Requirement: A refused keep keeps nothing

`keep_model` SHALL refuse by name and keep nothing: `NotOwned` for an id outside the calling mod's namespaces, in
`minecraft`, or with no calling mod; `TooManyParts` and `TooManyPolygons` past the limits of one tree;
`NotFinite` for a number that is not finite; `OverBudget` past the calling mod's limits. `free_model` SHALL refuse
an id not owned (`NotOwned`) or not kept (`Unknown`). On a host that does not draw, both SHALL answer `Unavailable`.

#### Scenario: Another mod's namespace

- **WHEN** mod `a` keeps a model under `b:thing`
- **THEN** the call answers `NotOwned` and nothing is kept

#### Scenario: Past the mod's budget

- **WHEN** a mod that has `KEPT_MODEL_MOD_MODELS` models keeps one more under a new id
- **THEN** the call answers `OverBudget` and its other models still draw

### Requirement: A refused draw draws nothing

`kept_model` SHALL answer false and draw nothing for an unknown or freed handle, an unknown sprite, an override
index not below the part count, more overrides than `KEPT_MODEL_MAX_PARTS`, or a pose number that is not finite.

#### Scenario: A bad index

- **WHEN** a draw lists an override with an index equal to the tree's part count
- **THEN** the draw answers false and draws nothing

### Requirement: Old calls keep their layout

Adding the kept-model calls SHALL change no existing call. The `wire_layouts` output before and after the change
SHALL differ only in the call count (three more) and three new call keys; the core layout and every other call's
layout hash SHALL be the same. A wasm mod built against the engine before the change SHALL load and draw as before.
A wasm mod that imports the new calls SHALL be refused, with a message naming a missing call, by an engine without
them.

#### Scenario: An old mod on the new engine

- **WHEN** `armed_villagers.hmod` built at `45808d0` runs on the new engine
- **THEN** it loads and its guards look and cost as on `45808d0`

#### Scenario: A new mod on the old engine

- **WHEN** a wasm mod that imports `keep_model` runs on `45808d0`
- **THEN** only that mod is refused, and the log names the missing call

### Requirement: Kept models are documented and tested

The calls SHALL have doc comments with their meaning, refusals and lifetime; the modding docs SHALL have a section
"Models the game keeps" with an example; the engine SHALL have unit tests of the store and the draw, a wire
loopback test, and a daily test of the draw before and after a reload listed in
`tools/ci/ignored-tests/daily-horizon-client-kept-models.txt`.

#### Scenario: The checks pass

- **WHEN** the engine's tests, clippy, fmt and the ignored-test row check run
- **THEN** all pass, and the daily test passes with `--ignored`
