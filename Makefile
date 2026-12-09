# Checks of this mod, and its WebAssembly build (`make wasm`). The shipping is craftorio-launcher's `make horizon-mods`;
# a tag v<version> publishes the package on GitHub (.github/workflows/release.yml).
.PHONY: hooks check wasm clothing-art
hooks:
	git config core.hooksPath .githooks

check:
	scripts/max-lines.sh
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test

# The WebAssembly package: OUT/armed_villagers.hmod, built against ../horizon (scripts/wasm-build.sh copies the mod
# into ../horizon/target/craftorio-mods/; this checkout stays as it is). scripts/ci-sources.sh fetches ../horizon
# (upstream Horizon at HORIZON_UPSTREAM_COMMIT; this mod has none yet: see HORIZON_UPSTREAM_BLOCKED).
wasm:
	@test -n "$(OUT)" || { echo "usage: make wasm OUT=<folder>"; exit 2; }
	scripts/wasm-build.sh ../horizon . $(OUT)

# The clothing template and the eye patch made from the model, then the clothing sampled from the owner's
# reference picture (docs/clothing-layout.md). REF is its path.
REF ?= ../horizon-work/art-refs/armed-villagers/guard-villager-hair-reference.png
clothing-art:
	cargo test --quiet clothing_art -- --ignored
	python3 -I tools/clothing-from-reference.py $(REF)
