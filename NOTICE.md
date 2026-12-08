# Notice

## The license of this mod

Armed Villagers is licensed as a whole under the GNU Lesser General Public License, version 3 or (at your option) any
later version (LGPL-3.0-or-later; the owner's decision, 2026-12-08). The full text is in `LICENSE`; the GPL text that it
builds on is in `LICENSES/GPL-3.0.txt`. The parts that come from the MIT-licensed originals below stay under their MIT
License, and their notices stay here, as the MIT License asks.

Copyright (c) 2026 Craftorio (the changes).

## The originals

Guard Villagers is by CGRLabs (https://github.com/CGR-Labs/guard-villagers), released under the MIT License
(Copyright (c) 2026 CGRLabs; the text is below).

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

## The MIT License of Guard Villagers by CGRLabs

The text of the `LICENSE` file that this repository had before 2026-12-08, kept as it is:

```
MIT License

Copyright (c) 2026 CGRLabs

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## The MIT License of Guard Villagers by seymourimadeit

The code files of https://github.com/seymourimadeit/guardvillagers are under the MIT License, Copyright (c) 2023-2026
seymourimadeit. Its `src/main/resources/` files are "All Rights Reserved"; none of them is in this mod. The MIT text is
the same as above, with that copyright line:

```
MIT License

Copyright (c) 2023-2026 seymourimadeit

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
