# Notice

Guard Villagers is by CGRLabs (https://github.com/CGR-Labs/guard-villagers), released under the MIT License
(`LICENSE`, Copyright (c) 2026 CGRLabs).

This repository is the Craftorio fork, branch `horizon`. It carries the WebAssembly mod (`hmod/` of upstream branch
`hmod/guard-villagers-0.8.0`, at commit cd571cd) at the repository root, built against craftorio/horizon
(`HORIZON_COMMIT`). Changes by Craftorio: the layout, the API path, the `horizon-mod.toml` without the `[wasm]` table
(our pipeline builds the package itself), the unit tests of `rules` moved to `src/rules/tests.rs` (400-line limit),
and two small changes that a newer clippy asks for. The mod's rules are unchanged. The old mixins bundle of upstream
`main` (0.7) is not part of this branch.

## The guard look

The look of a guard (`src/look/`, OpenSpec change `guard-look`) comes from seymourimadeit's Guard Villagers
(https://github.com/seymourimadeit/guardvillagers, branch `26.1.0`, commit `9074a04`), MIT License, Copyright (c)
2024-2026 seymourimadeit:

- the model geometry of `GuardModel.java` and `GuardArmorModel.java`, rebuilt with the mod API's builders
  (`src/look/model.rs`, `src/look/armour.rs`);
- the raised weapon of an aggressive guard, the shoulder pads, the quiver and the biome layer of
  `GuardRenderer.java` (`src/look/pose.rs`, `src/look/draw.rs`).

The textures `assets/armed_villagers/textures/entity/guard/*.png` are copied from the same mod. They are All Rights
Reserved, used privately with the owner's leave until we redraw them; `docs/replace-before-public.md` lists them.
