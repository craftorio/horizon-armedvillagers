# Notice

Guard Villagers is by CGRLabs (https://github.com/CGR-Labs/guard-villagers), released under the MIT License
(`LICENSE`, Copyright (c) 2026 CGRLabs).

Armed Villagers started as Craftorio's fork of its WebAssembly mod (`hmod/` of upstream branch
`hmod/guard-villagers-0.8.0`, commit cd571cd) and is built against craftorio/horizon (`HORIZON_COMMIT`). Craftorio
has changed it since: the name and id `armed_villagers`, the alert, sleep and care rules, swordsmen only (archers
are a separate mod), and the guard look below.

## The guard look

The look of a guard (`src/look/`, OpenSpec change `guard-look`) comes from seymourimadeit's Guard Villagers
(https://github.com/seymourimadeit/guardvillagers, branch `26.1.0`, commit `9074a04`), MIT License, Copyright (c)
2024-2026 seymourimadeit:

- the model geometry of `GuardModel.java` and `GuardArmorModel.java`, rebuilt with the mod API's builders
  (`src/look/model.rs`, `src/look/armour.rs`);
- the raised weapon of an aggressive guard, the shoulder pads, the quiver and the biome layer of
  `GuardRenderer.java` (`src/look/pose.rs`, `src/look/draw.rs`).

The textures `assets/armed_villagers/textures/entity/guard/*.png` are copied from the same mod (its base texture
with each biome layer merged in). They are All Rights
Reserved, used privately with the owner's leave until we redraw them; `docs/replace-before-public.md` lists them.
