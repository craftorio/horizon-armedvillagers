# Checks of this mod. The WebAssembly build and the shipping are craftorio-launcher's `make horizon-mods`.
.PHONY: hooks check clothing-art
hooks:
	git config core.hooksPath .githooks

check:
	scripts/max-lines.sh
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test

# The clothing template and the heads made from the model, then the clothing and the hair sampled from the owner's
# reference picture (docs/clothing-layout.md). REF is its path.
REF ?= ../horizon-work/art-refs/armed-villagers/guard-villager-hair-reference.png
clothing-art:
	cargo test --quiet clothing_art -- --ignored
	python3 -I tools/clothing-from-reference.py $(REF)
