# Notice

Guard Villagers is by CGRLabs (https://github.com/CGR-Labs/guard-villagers), released under the MIT License
(`LICENSE`, Copyright (c) 2026 CGRLabs).

This repository is the Craftorio fork, branch `horizon`. It carries the WebAssembly mod (`hmod/` of upstream branch
`hmod/guard-villagers-0.8.0`, at commit cd571cd) at the repository root, built against craftorio/horizon
(`HORIZON_COMMIT`). Changes by Craftorio: the layout, the API path, the `horizon-mod.toml` without the `[wasm]` table
(our pipeline builds the package itself), the unit tests of `rules` moved to `src/rules/tests.rs` (400-line limit),
and two small changes that a newer clippy asks for. The mod's rules are unchanged. The old mixins bundle of upstream
`main` (0.7) is not part of this branch.
