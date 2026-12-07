# Design: archers

Short names as in `proposal.md` (`H/`, `HC/`, `HV/`, `M/`, `A/`, `L/`, `S/`).

## Facts this design stands on

- A mod adds a vanilla goal with `mob_add_goal(mob, priority, &GoalSpec)` (`HV/host/mobs.rs:284`), built by
  `boxed_goal` (`HC/game/modding/native_mob_goals.rs:77-97,314-515`). `GoalSpec` has no ranged kind
  (`HV/entity/types.rs:403-540`). `goals()` names a goal by `goal_id` (`native_mob_goals.rs:20-44`); a name it does
  not know passes through as it is.
- The engine has the two ranged goals, generic over any `Mob`: `CrossbowAttack` (`HC/mobs/illager.rs:463-639`,
  `crossbow_goal` `:484`, used by the pillager `:64` and the piglin `HC/mobs/piglin.rs:1470`, radius 8) with its
  shot `shoot_crossbow` (`illager.rs:642-698`); `BowAttack` (`HC/mobs/undead.rs:764-891`, radius 15 for skeletons
  `:680`) with its shot `perform_ranged_attack` (`undead.rs:936-997`). Ammunition of a mob is a new plain arrow
  (`HC/game/items/crossbow.rs:175-230`, `Monster.getProjectile`).
- Each call is checked at load by name and by a hash of its signature and the layouts of the types it reaches
  (`H/crates/horizon-mod-api-gen/src/wire/names.rs:330-418`, `call_layouts`). A call a mod does not import is no
  refusal (`H/crates/horizon-mod-wasm/src/calls.rs:1-5`; `HV/wire/mod.rs:137-139`). The core hash holds only the
  transport's own payloads and codecs (`H/crates/horizon-mod-api-gen/src/wire/mod.rs:697-711`), not the types of
  the calls. `H/crates/horizon-mod-api/examples/wire_layouts.rs:1-23` prints the core hash and every call's hash.
- A mob's arrow can hit any entity but its owner (`HC/projectiles.rs:1717-1731`); no team rule between mobs
  (`HC/game/mobs/creatures/projectile_world.rs:116-121`).
- A mob tick sees the other mobs as `MobWorld::others` (`HC/mobs.rs:3371`), by area with `others_near`
  (`HC/mobs/world.rs:669`), and one player (`HC/mobs.rs:3356-3365`). `Aabb::clip(start, end)` is in
  `H/crates/horizon-core/src/geometry/mod.rs:574-579`.
- The base mod arms guards each level tick: it fills only empty slots, gives a shield by a role taken from the
  run-time entity id, and adds a missing melee goal at priority 1 (`M/src/server.rs:98-192`, `M/src/rules.rs:121-145`).
  Guard tag `armed_villagers:guard`, archer tag `armed_villagers:archer` (unused), village key tags `gv:p:`,
  `gv:q:`, `gv:r:` (`M/src/rules.rs:45-52`).

## D1. The engine call: a new call and a new Wire type

```rust
// HV/entity/ranged_goal.rs (new), beside GoalSpec's file
#[non_exhaustive] #[derive(Clone, Debug, Wire)]
pub enum RangedGoal {
    /// RangedBowAttackGoal(speed, attackIntervalMin, attackRadius)
    Bow { speed: f64, interval: i32, radius: f32, friends: Vec<MobFilter> },
    /// RangedCrossbowAttackGoal(speed, attackRadius)
    Crossbow { speed: f64, radius: f32, friends: Vec<MobFilter> },
}
impl RangedGoal { pub fn id(&self) -> &'static str } // "ranged_bow_attack" / "ranged_crossbow_attack"

// HV/host/mobs.rs, beside mob_add_goal (Side: server)
fn mob_add_ranged_goal(&mut self, mob: MobRef, priority: i32, goal: &RangedGoal) -> bool;
```

- The fields are vanilla's constructor parameters, as `GoalSpec`'s are; `friends` is the one addition. An empty
  `friends` is vanilla's goal.
- `friends` is a list of the existing `MobFilter` (`Player` or `Species(ids)`), so a list can name the player and
  species together. `MobFilter` itself does not change, so `GoalSpec`'s hash, which reaches it, stays.
- Refused (false), as `add_goal` refuses: a stale or unavailable mob, a client, the dragon, a mob that is not a
  `PathfinderMob` (bat, ghast, phantom); a speed or a radius that is not finite or is negative; a negative
  interval; an empty or unknown species list in `friends`.
- On a mob: `native_mob_ranged_goal.rs` (new, under `HC/game/modding/`) finds the mob as `mob_add_goal` does and
  adds `CrossbowAttack` or `BowAttack` with the friends to its goal selector. `species_list` of
  `native_mob_goals.rs:519` becomes `pub(super)` so both files share it.
- Ids: `goal_id` gets two arms, `"CrossbowAttack" => "ranged_crossbow_attack"` and
  `"BowAttack" => "ranged_bow_attack"`, the snake case of vanilla's class names, as the other kinds. A pillager's
  and a piglin's own goal then reads under the same id (today `CrossbowAttack`); `remove_goal` by that id removes
  them too, as vanilla's `removeAllGoals` by class does. Docs say so.
- Both kinds of mod: a host call is the same for native and wasm mods; it gets no `Not on wasm` mark.

Options not taken:

- A `GoalSpec::RangedAttack` variant: changes `GoalSpec`'s layout, so `add_goal` and `add_target_goal` change
  their hash, and the base mod would load on only one engine (the owner's decision).
- One name `ranged_attack`: vanilla has a `RangedAttackGoal` (snow golem, witch); upstream may add it under that
  id later.
- Two calls, one per weapon: two imports for one idea; the enum is how `GoalSpec` does it.

## D2. Proof that old calls keep their layout

`L/scripts/` gets no new script; the coder writes `scratchpad/archers/layouts.sh` (not committed):

1. At `45808d0`: `cargo run -q -p horizon-mod-api --example wire_layouts > before.json`.
2. At the new commit: the same into `after.json`.
3. `diff before.json after.json` must show only: `count` one more, and one new line whose key names
   `mob_add_ranged_goal`. `core` is the same. Every other key has the same `layout`, so `mob_add_goal`,
   `mob_add_target_goal`, every hook, every other call.

The same compare runs in upstream's CI as `tools/ci/surface_report.py` (named in `wire_layouts.rs:4-6`); the coder
runs it too when it runs locally. In game: the base mod's `.hmod` built at `45808d0` loads on the new engine
(task 2.3).

## D3. The friendly-fire check, and what the archer does when blocked

New file `HC/mobs/ranged_friends.rs`:

```rust
pub struct Friends { pub players: bool, pub species: Vec<Species> }
/// True when a friend's box, grown by 0.3, meets the line from the shooter's shot point to the target.
pub fn line_blocked(m: &Mob, who: Who, w: &MobWorld, friends: &Friends) -> bool
```

- The line: from where the arrow starts (`x, eye_y - 0.1, z`, as both shots, `illager.rs:655`, `undead.rs:941`)
  to the middle of the target's box. The boxes grow by 0.3, the most an arrow's search grows them
  (`ProjectileUtil.computeMargin`, `HC/projectiles.rs:1711-1716`).
- Friends: the mobs of `others_near(the line's box, grown by 1)` that are alive, not removed, not the shooter,
  not the target, and of a friend species; and the player the tick sees, when `players` is set and it is not the
  target. `Aabb::clip` on each.
- In the goals: a field `friends: Option<Arc<Friends>>`, `None` for vanilla mobs (no change for them).
  `CrossbowAttack` checks in `Ready` (`illager.rs:630-636`): blocked, it stays `Ready` (still charged). `BowAttack`
  checks when the pull is full (`undead.rs:871-876`): blocked, it keeps the bow drawn.
- **Wait or strafe: both.** A blocked archer holds the shot and steps sideways: `m.ai.mov.strafe(0.0, ±0.5)`, the
  side flipped every 40 blocked ticks. Why: a crossbow goal stands still once in range (`illager.rs:580-583`), so
  only waiting could hold it behind a villager for ever; the bow goal already strafes in range (`undead.rs:843-863`).
- Limits, written in the docs: a straight line, not the arc or the spread; only the one player the tick sees.

## D4. Small parts of the goals for a mod's mob

- The bow shot plays `entity.skeleton.shoot` and adds the stray's, bogged's and parched's effects
  (`undead.rs:949-954,990-996`). For a goal from the call the sound is the player's bow shot
  (`entity.arrow.shoot`); the effects are by species, so a villager gets none. The sound becomes a field.
- `CrossbowAttack` sets `m.extra.flag` while charging (`illager.rs:589,605`): the pillager's charging data. It is a
  species' own flag (`HC/mobs.rs:1202`); no villager code reads it (grep in `HC/mobs/villager*.rs`: none). The goal
  from the call leaves it alone (a field), so a mod's mob keeps its own meaning of the flag.
- `CrossbowAttack.stop` clears the target (`illager.rs:540-548`), as vanilla's. Kept.

## D5. The archers mod: arrows pass through friends

An archer's arrow that strays into a villager (guards are villagers) or an iron golem passes through it:
`projectile_impact` (`HV/hooks/interaction_key_mapping_triggered.rs:20-46`; the mod also sets
`hears_projectile_impacts`, notes `HV/hooks/notes.rs:2301`) is canceled when the owner is an archer and the hit
entity's kind is `minecraft:villager` or `minecraft:iron_golem`. A canceled projectile flies on
(notes `:2301`). The hook has no host, so the mod keeps the archers' entity ids in a static set, refreshed at
each sweep (D7). Players are not passed through (question 3).

## D6. Arm poses: what the client needs, and the workaround

The client of a tracked mob knows its item use (`HC/game/network/remote_mob_data.rs:69-80`, `using_item`,
`using_off_hand`) and its aggressive flag (`:92-97`), and the arm-pose hooks get them, but only for humanoid
models (`HC/game/interface/perspective.rs:1426-1461`); a villager is drawn by its own model. A client mod cannot
read them for a mob: `living_used_item_hand` answers on a client for the local player only
(`HV/host/living.rs:224-228`), `mob_is_aggressive` is server-only (`HV/host/mobs.rs:123-127`), and `MobRender`
has neither (`HV/game.rs:435-464`). The same gap is `guard-look`'s H2.

**Choice: no engine change.** The base mod's synced attachment `armed_villagers:guard_look` (`guard-look` D1) gets
one more field, `ranged: u8` (0 none, 1 drawing a bow, 2 charging a crossbow, 3 holding a charged crossbow), with
default 0. The server writes it in its per-tick guard pass, only when it changes, from server reads: the main-hand
item, `living_used_item_hand` (works for mobs on the server, `HC/game/modding/native_living_writes.rs:194-209`),
and whether the crossbow is charged (`minecraft:charged_projectiles` through `ItemStack::components`,
`HV/item/item_stack.rs:334`; if that read fails: `aggressive` and not using). The client starts the bow pull or the
crossbow charge at the tick the field changed: a pose may start a tick late, never cut (the owner's rule).
The base mod's `pose.rs` (from `guard-look` D4) gets vanilla's `BOW_AND_ARROW`, `CROSSBOW_CHARGE` and
`CROSSBOW_HOLD` arm poses, and the quiver shows when a bow or crossbow is in hand.

The poses live in the base mod, not the archers mod: the base mod draws the guards, and the field says what any
guard does with a ranged weapon, whoever gave it. The base mod needs nothing from the archers mod.

Option not taken (put off, a row in `L/docs/horizon-fork.md`): a client read of a tracked mob's item use and
aggressive flag (a new call, no change to existing layouts). It would drop the attachment's `ranged` and
`aggressive` fields.

## D7. The archers mod

**Where it lives: its own repository** `craftorio/horizon-armedvillagers-archers` (private), checkout
`../horizon-armedvillagers-archers`. A subfolder of `M/` does not work with our tools:

- `make horizon-bump` refuses a checkout without its own `.git` (`L/scripts/horizon-bump.sh:34-36`) and pins one
  `HORIZON_COMMIT` per checkout root (`:64-67`);
- the wasm builds expect `path = "../horizon/crates/horizon-mod-api"` and rewrite it to their work folder
  (`L/scripts/horizon-mods.sh:52-56`, `S/scripts/build-server-mods.sh:24-40`); from a subfolder the path is
  `../../horizon/...` and the build stops;
- `L/scripts/horizon-lib.sh:39-45` checks "clean" and "pushed" per git repository.

The new repository copies the base mod's layout: `Cargo.toml` (the API by path), `horizon-mod.toml`,
`HORIZON_COMMIT` (the bumped engine), `.cargo/config.toml` (the shared target), `Makefile` (`make check`),
`scripts/max-lines.sh`, `.githooks`, `LICENSE` (from `horizon-ironchest`), `NOTICE.md`, `README.md`. It goes into
`REPOS` of `L/scripts/agents-sync.sh`.

**Package:** id `armed_villagers_archers`, wasm, `side = "server"`: all it does runs on the server (goals, items,
the impact hook); players need not install it, and `S/mods.toml` lists it as a server wasm mod. No
`[dependencies]` entry.

**Hooks:** `register` (item keys), `register_configs` and the two config hooks, `level_tick_post` (server),
`hears_projectile_impacts`, `projectile_impact`, and `entity_join_level` if its host can add goals (task 4.5).

**Each sweep** (every 20 level ticks):

1. Survey the level: villagers with the guard tag, alive, grown; their tags (archer tag, village key tags),
   main-hand and off-hand items.
2. Pure rule `pick` (`A/src/rules.rs`, unit tests): per village key, `want = round(guards × share)`. Too few: pick
   guards that are not archers, those without a shield first, then by the lowest id. Too many: the newest picks
   go back. A guard without a village key yet waits for the next sweep. The weapon of a new archer: a bow for
   `bow_share` of them (by id), else a crossbow.
3. Arm each archer, each step only when missing: the archer tag; the weapon in the main hand (the sword goes);
   the off hand emptied of a shield; the ranged goal at priority 0 when `goals()` has neither ranged id, with
   `friends = [Species([villager, iron_golem]), Player]` (Player only if `friends_players`).
4. An archer that goes back: tag off, `remove_goal` of its ranged id, main hand emptied; the base mod gives it a
   sword on its next tick (it fills empty slots, `M/src/server.rs:119-123`).
5. Refresh the static set of archer ids for D5.

**The melee goal stays.** The base mod adds a missing melee goal each tick (`M/src/server.rs:167-176`), so removing
it would fight the base mod. The ranged goal sits at priority 0 and the melee goal at 1, and both take `MOVE` and
`LOOK`: while the ranged goal runs (any time the archer holds its weapon and has a target), the melee goal cannot
start. If the weapon is lost, the archer fights in melee.

**Config** `armed_villagers_archers.toml` (server, per world): `[archers] share = 0.34`, `bow_share = 0.0`,
`speed = 1.0`, `crossbow_radius = 8.0`, `bow_radius = 15.0`, `bow_interval = 20`, `friends_players = true`,
`pass_through = true`. The numbers are vanilla's pillager and skeleton (`illager.rs:64`, `undead.rs:680`).

**Without the base mod** the archers mod finds no guards and does nothing. **Without the archers mod** the base
mod has only swordsmen; a world that had archers keeps their crossbows (and they fight in melee) until a player
takes the archers mod out for good; the README says so.

## D8. Rollout and the engine bump

1. The engine commit in a worktree `../horizon-work/horizon-ranged-goal`, on our fork's `main`, pushed; a row in
   "In the fork, to send upstream" of `L/docs/horizon-fork.md`; a decision line in `L/docs/decisions.md`.
2. The main session runs `make horizon-bump COMMIT=<sha>`: every checkout of `S/mods.toml` gets the sha, the new
   repository too once it is listed.
3. `S/mods.toml` (branch `armed-villagers`, where `armed_villagers` waits): a `[[wasm]]` entry
   `armed_villagers_archers`, `side = "server"`, `checkout = "../horizon-armedvillagers-archers"`.
4. `make horizon-release`: one full release.
5. Later: a merge request to GitLab `horizon-rust/horizon`, then Sunrise (`L/docs/horizon-fork.md:25-29`).

Rows of "Needed, put off" that could ride the same bump (question 6):

| Row (`L/docs/horizon-fork.md`) | Size | Changes an existing layout? | Helps |
|---|---|---|---|
| `:130` a client reads a tracked mob's health (`HC/game/modding/native_living_refs.rs:140-148`) | tiny | no (behaviour only) | Ascension's plate |
| `:142` `HumanoidRenderState` gets the entity id and head pitch | small | yes: the arm-pose hooks' snapshot; wasm Held Lights must be rebuilt | Held Lights; not `guard-look` (a villager has no humanoid arm path) |
| new: a client read of a tracked mob's item use and aggressive flag (D6) | small | no (new call) | `guard-look` and D6 drop two attachment fields |

## D9. Horizon changes

- **Made in this change:** the ranged goal call (D1-D4). Recorded in `L/docs/horizon-fork.md` in the same task.
- **Put off, with a workaround:** the client read of a mob's item use and aggressive flag (D6, workaround: the
  attachment field); a friendly-fire check against every player, not only the one a mob tick sees (D3, workaround:
  none, question 3).
