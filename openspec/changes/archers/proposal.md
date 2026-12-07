# Archers: guards with a crossbow or a bow

Short names for paths in this change:

- `H/` is our Horizon fork `../horizon` at `45808d0` (`HORIZON_COMMIT`). `HC/` is `H/crates/horizon-client/src/`,
  `HV/` is `H/crates/horizon-mod-vocab/src/`.
- `M/` is this repository (the base mod `armed_villagers`). `A/` is the new repository of the archers mod
  (`../horizon-armedvillagers-archers`, design D7).
- `L/` is `../craftorio-launcher`, `S/` is `../horizon-server`.

## Why

Archers were in the plan from the start (`../horizon-vanillaworld/PLAN.md:115-118`). Today every guard fights with
a sword: the engine gives a mod no ranged attack goal, so the base mod keeps its archer code switched off
(`M/src/rules.rs:30-36`). A village with only swordsmen loses to skeletons and pillagers that shoot from afar.

The owner's decisions (`L/docs/decisions.md`, 2026-12-07, "Armed Villagers archers: a new engine call and a second
package"):

- the engine gets a **new host call**, a ranged attack goal for a mob (crossbow or bow, no shot when a friend is in
  the line), built on the engine's own `CrossbowAttack` and `BowAttack`; `GoalSpec` stays as it is;
- the archers are a **separate small wasm mod** `armed_villagers_archers` with no dependency edge to
  `armed_villagers`. A wasm mod cannot ask at run time whether the engine has a call: the game checks every import
  at load and refuses the whole mod on a mismatch (`H/crates/horizon-mod-wasm/src/calls.rs:1-5`). A refused mod
  takes its dependents with it (`H/crates/horizon-mod-wasm/src/lib.rs:409-440`), so with no edge an engine
  without the call refuses only the archers, and the base mod runs with swordsmen.

Why it exists (the game design rule): an archer guards the village from a distance, behind the swordsmen and the
golem. Nothing else in the pack gives the village a ranged defender. Overlaps: the vanilla pillager (a hostile
crossbowman, same goal) and the skeleton (same bow goal); no mod of ours has friendly archers.

## What changes

1. **Engine (our fork, one commit, upstream-friendly).** A new host call
   `mob_add_ranged_goal(mob, priority, &RangedGoal)` (on a handle: `mob.add_ranged_goal(host, priority, &goal)`),
   with a new Wire type `RangedGoal { Bow { speed, interval, radius, friends }, Crossbow { speed, radius, friends } }`.
   `friends: Vec<MobFilter>` reuses `MobFilter` unchanged (`HV/entity/types.rs:389-401`). The goals are the
   engine's `BowAttack` (`HC/mobs/undead.rs:764-891`) and `CrossbowAttack` (`HC/mobs/illager.rs:463-639`), with a
   friendly-fire check before each shot: no shot while the line from the eye to the target clips a friend; the
   archer holds the shot and steps aside (design D3). `goals()` names them `ranged_bow_attack` and
   `ranged_crossbow_attack`. `GoalSpec`, `add_goal` and `add_target_goal` stay byte-identical; a script proves
   every old call's layout hash is unchanged (design D2). Docs, notes, tests and a daily test row as
   `L/docs/horizon-fork.md` wants. One `make horizon-bump`.
2. **A new wasm mod `armed_villagers_archers`** in its own private repository (design D7), side `server`. It finds
   the guards by the base mod's tags, makes a share of them archers (its own config), gives each a crossbow or a
   bow and the ranged goal, and lets the arrows of an archer fly through villagers and iron golems. Idempotent:
   tags, items and goals are read back before each write, so a reload or a chunk load arms an archer once.
3. **Small changes to the base mod** (`M/`): no shield for a guard that holds a bow or a crossbow; the dead archer
   stub goes; and, with the guard look (change `guard-look`), the arm poses of drawing a bow and of charging and
   holding a crossbow, and the quiver (design D6).
4. **Rollout:** one engine bump and one full release (design D8).

## Features of the original, and what is left out

The idea comes from seymourimadeit's Guard Villagers (MIT code; we take ideas, not code or assets).

| The original's archers | Here |
|---|---|
| Guards with a crossbow (and a bow) shoot at enemies | yes: crossbow by default, bows by a config share |
| No shot through a villager or a golem in the line | yes: the engine's friendly-fire check, and arrows that pass through friends |
| Arm poses of a bow and a crossbow, a quiver | yes, with `guard-look` (design D6) |
| A player gives a guard a weapon through its menu | left out: the equip menu waits for the CUI rework (`PLAN.md:111`) |
| Arrows from the guard's inventory, tipped arrows | left out: a mob's ammunition is a plain arrow (`HC/game/items/crossbow.rs:193-230`); our guards have no inventory |
| Firework rockets in a crossbow | left out: plain arrows only |

## Non-goals

- No change to `GoalSpec`, `MobFilter`, `add_goal` or `add_target_goal`, or to any other existing call's layout.
- No dependency edge between the two mods, in either direction.
- No change to vanilla mobs: a pillager, piglin or skeleton shoots as before (an empty friends list is vanilla).
- No engine change for the arm poses (design D6); the client reads come later if ever (a put-off row).
- No new entity type and no new item.

## Risks

- **Old wasm mods must still load.** Proof in design D2: the core layout and every old call's hash are the same
  before and after.
- **The check is a straight line.** An arrow arcs and spreads (`HC/mobs/illager.rs:684-689`). A stray arrow is
  caught by the archers mod, which lets an archer's arrow pass through villagers and golems (design D5).
- **A vanilla arrow hurts any mob it meets but its owner** (`HC/projectiles.rs:1717-1731`; the team rule is for
  two players only, `HC/game/mobs/creatures/projectile_world.rs:116-121`). Without D5 a stray arrow would hurt a
  villager, and the base mod's alert (`M/src/server/alert.rs:31-49`) would send the guards at the archer.

## Open questions for the owner

1. **Crossbow or bow?** **Recommended:** crossbows for all archers by default (`bow_share = 0.0`): it fits the
   villagers against the pillagers, and the crossbow shoots harder at the start. The config allows a share of bows.
2. **How many archers?** **Recommended:** one in three guards of a village (`share = 0.34`, rounded to the
   nearest): a village of 3 to 5 guards gets one archer, a village with 1 guard none.
3. **Do players count as friends?** **Recommended:** yes for the check before a shot (the archer does not shoot
   while a player who is not its target stands in the line); no for the pass-through (an arrow that strays into a
   player hits). The engine sees only the player its mob tick sees (`HC/mobs.rs:3356-3365`), so in multiplayer a
   second player in the line may be hit; the cost of more is a bigger engine change.
4. **Where does the mod live?** **Recommended:** its own private repository `craftorio/horizon-armedvillagers-archers`
   (design D7: our bump and build scripts take only a repository root as a checkout).
5. **Licence of the new mod?** **Recommended:** GPL-3.0-only, as all our Horizon mods (`L/docs/agent-rules.md`); it
   is our own code. (The base mod is still MIT.)
6. **Other engine rows in the same bump?** See design D8. **Recommended:** only the ranged goal, plus the row
   "a client reads a tracked mob's health" if Ascension wants it now (tiny, no layout change). Leave the
   `HumanoidRenderState` row: it changes the arm-pose hooks' layout and does not help `guard-look`.
7. **Order with `guard-look`.** **Recommended:** the engine and the archers mod first (they work with the plain
   villager look); the poses (tasks 6) after `guard-look` tasks 1-5.
