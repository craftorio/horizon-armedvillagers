# Notice

## The license of this mod

Armed Villagers is licensed as a whole under the GNU Lesser General Public License, version 3 or (at your option) any
later version (LGPL-3.0-or-later; the owner's decision, 2026-12-08). The full text is in `LICENSE`; the GPL text that it
builds on is in `LICENSES/GPL-3.0.txt`. The parts that come from the MIT-licensed original below stay under its MIT
License, and its notice stays here, as the MIT License asks.

Copyright (c) 2026 Craftorio (the changes).

## The original

Guard Villagers is by CGRLabs (https://github.com/CGR-Labs/guard-villagers), released under the MIT License
(Copyright (c) 2026 CGRLabs; the text is below).

Armed Villagers started as Craftorio's fork of its WebAssembly mod (`hmod/` of upstream branch
`hmod/guard-villagers-0.8.0`, commit cd571cd) and is built against craftorio/horizon (`HORIZON_COMMIT`). Craftorio
has changed it since: the name and id `armed_villagers`, the alert, sleep and care rules, swordsmen only (archers
are a separate mod), and the guard look below. The idea of village guards also comes from seymourimadeit's original
Guard Villagers for Java Minecraft (no code of it is used).

## The guard look

The look of a guard (`src/look/`, OpenSpec changes `guard-look` and `look-villager-skin`) is our own work. It keeps no
code of seymourimadeit's Guard Villagers (https://github.com/seymourimadeit/guardvillagers, MIT License, Copyright (c)
2023-2026 seymourimadeit): that mod is only the source of the idea (a village that has its own guards, with sword,
shield and armour). The first versions rebuilt three of its files (`GuardArmorModel.java`, `GuardModel.java`,
`GuardRenderer.java`); on 2026-12-08 the owner had that code swapped out, and none of it is left, so the MIT text of
that mod is no longer carried here.

- The model's head, nose, hat, body and legs follow the numbers of vanilla's villager and zombie villager models,
  read from the game's model data (`src/look/model.rs`), so the vanilla villager textures fit it.
- The armour is vanilla's own zombie villager armour layers, baked by name from the game's model data
  (`src/look/armour.rs`), with vanilla's armour textures; none of it is shipped.
- The pose (`src/look/pose.rs`) is our code of the humanoid motion of vanilla's `HumanoidModel`, with a weapon pose of
  our own: low at rest, raised in a fight, and a swing that winds up and strikes.
- The shoulder pads are painted in the clothing texture. There is no quiver and no pad box.
- The vanilla villager skin and type layers are drawn by name and not shipped.
- The clothing textures `assets/armed_villagers/textures/entity/guard/clothing_<type>.png` and the heads are made
  from the owner's own reference pictures (he made them, so their pixels may be used) by `tools/clothing-from-reference.py`
  (`docs/clothing-layout.md`). The coat colours are the RGB values of the robes of vanilla's villager type textures;
  no vanilla texture is shipped. `docs/art/clothing-template.png` is ours, made by our code from the model
  (`src/look/art.rs`).
- The original's textures are gone (`docs/replace-before-public.md`).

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
