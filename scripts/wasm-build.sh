#!/usr/bin/env bash
# A copy of craftorio-launcher's scripts/horizon-wasm-mod.sh (keep the two the same; craftorio-launcher is private,
# so the release workflow cannot use that one). `make wasm` and .github/workflows/release.yml run it.
#
# Builds one WebAssembly mod into a .hmod, against the Horizon checkout the game is built from
# (scripts/horizon-mods.sh runs it for each mod; a mod's `make wasm` runs it too). Its mod tool builds a wasm mod with
# no downloaded SDK only inside a game checkout, so the mod is copied to <checkout>/target/craftorio-mods/<name>/.
#
# A mod checkout names the API as `../horizon/crates/horizon-mod-api`: the Horizon checkout beside it. A crate it
# builds in from another checkout beside it (`craftorio_ui = { package = "craftorio-ui", path = "../horizon-ui" }`)
# is copied beside the mod's copy, to target/craftorio-mods/horizon-ui/, so the same relative path works there. The
# mod tool only makes such a path absolute, so the crate must be there and use the same API crate.
#
#   scripts/wasm-build.sh <horizon checkout> <mod checkout> <out folder>
set -euo pipefail

usage="usage: wasm-build.sh <horizon checkout> <mod checkout> <out folder>"
src=$(cd "${1:?$usage}" && pwd)
mod=$(cd "${2:?$usage}" && pwd)
mkdir -p "${3:?$usage}"
out=$(cd "$3" && pwd)
stage=$src/target/craftorio-mods
api='path = "../../../crates/horizon-mod-api"'

(cd "$src" && cargo build --release --locked -q -p cargo-horizon-mod)
tool="$src/target/release/cargo-horizon-mod"

# copies <checkout>'s <parts> to $stage/<its folder name> and points its API path at the game checkout
copy() {
  local from=$1 to
  to=$stage/$(basename "$from")
  shift
  rm -rf "$to"
  mkdir -p "$to"
  for part in "$@"; do
    [[ -e "$from/$part" ]] && cp -R "$from/$part" "$to/"
  done
  # the API by its place in the checkout instead of beside it
  sed -i.orig "s|path = \"\.\./horizon/crates/horizon-mod-api\"|$api|" "$to/Cargo.toml"
  rm -f "$to/Cargo.toml.orig"
  grep -q "$api" "$to/Cargo.toml" \
    || { echo "$from/Cargo.toml: horizon-mod-api must be the path ../horizon/crates/horizon-mod-api"; exit 1; }
}

# the crates from checkouts beside the mod (path = "../horizon-<name>"), and theirs in turn
crates() {
  sed -n -E 's|.*path = "\.\./(horizon-[A-Za-z0-9_-]+)".*|\1|p' "$1/Cargo.toml" | sort -u
}

# only what the package is made of: the mod tool refuses other files (a README, rustfmt.toml...)
copy "$mod" Cargo.toml horizon-mod.toml src assets data icon.png
done_crates=" "
todo=$(crates "$mod")
while [[ -n $todo ]]; do
  next=""
  for name in $todo; do
    [[ $done_crates == *" $name "* ]] && continue
    from=$(dirname "$mod")/$name
    [[ -f $from/Cargo.toml ]] || { echo "$mod: the crate ../$name is not there"; exit 1; }
    copy "$from" Cargo.toml src assets
    done_crates="$done_crates$name "
    next="$next $(crates "$from")"
  done
  todo=$(echo "$next" | xargs)
done

work=$stage/$(basename "$mod")
(cd "$work" && "$tool" horizon-mod build --wasm)
install -m 0644 "$work"/target/horizon-mod/*.hmod "$out/"
