# Notice

Guard Villagers is by CGRLabs (https://github.com/CGR-Labs/guard-villagers), released under the MIT License
(`LICENSE`, Copyright (c) 2026 CGRLabs).

Armed Villagers started as Craftorio's fork of its WebAssembly mod (`hmod/` of upstream branch
`hmod/guard-villagers-0.8.0`, commit cd571cd) and is built against craftorio/horizon (`HORIZON_COMMIT`). Craftorio
has changed it since: the name and id `armed_villagers`, the alert, sleep and care rules, swordsmen only (archers
are a separate mod), and the guard look below.

## The guard look

The look of a guard (`src/look/`, OpenSpec changes `guard-look` and `look-villager-skin`):

- The model's head, robe, arms and legs follow the numbers of vanilla's villager and zombie villager models, read
  from the game's model data (`src/look/model.rs`), so the vanilla villager textures fit it. The armour model and
  the raised weapon, the shoulder pads and the quiver come from seymourimadeit's Guard Villagers
  (https://github.com/seymourimadeit/guardvillagers, branch `26.1.0`, commit `9074a04`), MIT License, Copyright (c)
  2024-2026 seymourimadeit: `GuardArmorModel.java`, `GuardModel.java` and `GuardRenderer.java`, rebuilt with the
  mod API's builders (`src/look/armour.rs`, `src/look/model.rs`, `src/look/pose.rs`, `src/look/draw.rs`).
- The vanilla villager skin and type layers are drawn by name and not shipped.
- The clothing textures `assets/armed_villagers/textures/entity/guard/clothing_<colour>.png` and
  `docs/art/clothing-template.png` are ours, made by our code from the model (`src/look/art.rs`). Their style
  follows a tunic reference picture the owner chose; no pixel of it, of vanilla or of the original mod is in them.
  The original's textures are gone (`docs/replace-before-public.md`).
