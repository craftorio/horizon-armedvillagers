# Checks of this mod. The WebAssembly build and the shipping are craftorio-launcher's `make horizon-mods`.
.PHONY: hooks check clothing-art
hooks:
	git config core.hooksPath .githooks

check:
	scripts/max-lines.sh
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test

# The clothing template, the placeholder clothing in each uniform colour and the faces, made from the model
# (docs/clothing-layout.md).
clothing-art:
	cargo test --quiet clothing_art -- --ignored
