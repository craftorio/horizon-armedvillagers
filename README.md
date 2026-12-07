# Armed Villagers — WebAssembly `.hmod`

Craftorio's village guards (private for now). Based on Guard Villagers 0.8.0 by CGRLabs (MIT) and ideas from
seymourimadeit's Guard Villagers (MIT code).


Guard Villagers 0.8.0 for Horizon's sandboxed mod API, by CGRLabs (MIT). This is the Craftorio fork, branch
`horizon`: the mod sits at the repository root and builds against craftorio/horizon (`HORIZON_COMMIT`).

- **id:** `armed_villagers`
- **kind:** WebAssembly (`mod`, side `both`)
- **Target:** `wasm32-wasip1`

## Behaviour

On each server-side level tick the mod surveys villagers, groups nearby villagers into villages,
and hires `ceil(regular * 2 / 3)` guards per village. Guards are persistent entities marked with a
mod-owned tag; they are equipped with iron armour and an iron sword, shield or crossbow, and get
melee, hurt-by-target and nearest-hostile goals. Babies born near guards are converted into guards
when the village is short, surplus guards lend to a neighbouring village before new hires happen,
and attacking one guard alerts the rest.

The village rules are host-free in `src/rules.rs` and covered by unit tests. `src/server.rs` is the
thin adapter to Horizon handles, goals, equipment and item keys.

## Build and check

`make check` runs the line limit, `cargo fmt --check`, clippy with `-D warnings` and the tests. The wasm package is
built by `make horizon-mods` of craftorio-launcher (see `docs/decisions.md` there). See `NOTICE.md` for credits.
