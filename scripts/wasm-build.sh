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
# The build is incremental (2026-12-09: a texture change took 15 minutes to reach dev, because every build began
# with an empty target/):
# - The copy keeps its target/ (the mod tool builds into <copy>/target/horizon-mod) and its Cargo.lock. Only the
#   files that changed are written, so they get the current time and Cargo builds them again; the others keep
#   their time and Cargo reuses their build. A file gone from the checkout goes from the copy too.
# - A cache of built packages, <checkout>/target/craftorio-mods/hmod-cache/<mod folder>/<key>/: the key is the
#   commit of the mod, of each crate it builds in and of Horizon, the Rust version and this script. When the cache
#   has the key, the package is taken from it and nothing is built. A checkout with changes, new or ignored files
#   in what is copied has no key: it is always built. The 3 newest keys of each mod stay.
# It prints one line "wasm <folder>: reused ..." or "wasm <folder>: built ...".
#
#   scripts/wasm-build.sh <horizon checkout> <mod checkout> <out folder>
set -euo pipefail

usage="usage: wasm-build.sh <horizon checkout> <mod checkout> <out folder>"
src=$(cd "${1:?$usage}" && pwd)
mod=$(cd "${2:?$usage}" && pwd)
mkdir -p "${3:?$usage}"
out=$(cd "$3" && pwd)
stage=$src/target/craftorio-mods
name=$(basename "$mod")
api='path = "../../../crates/horizon-mod-api"'
mod_parts=(Cargo.toml horizon-mod.toml src assets data icon.png)
crate_parts=(Cargo.toml src assets)
started=$SECONDS
tmp=$(mktemp -d "${TMPDIR:-/tmp}/wasm-build.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

(cd "$src" && cargo build --release --locked -q -p cargo-horizon-mod)
tool="$src/target/release/cargo-horizon-mod"

# the crates from checkouts beside the mod (path = "../horizon-<name>"), and theirs in turn
crates() {
  sed -n -E 's|.*path = "\.\./(horizon-[A-Za-z0-9_-]+)".*|\1|p' "$1/Cargo.toml" | sort -u
}
deps=()
seen=" "
todo=$(crates "$mod")
while [[ -n $todo ]]; do
  next=""
  for crate in $todo; do
    [[ $seen == *" $crate "* ]] && continue
    from=$(dirname "$mod")/$crate
    [[ -f $from/Cargo.toml ]] || { echo "$mod: the crate ../$crate is not there"; exit 1; }
    deps+=("$from")
    seen="$seen$crate "
    next="$next $(crates "$from")"
  done
  todo=$(echo "$next" | xargs)
done

# the cache key on stdout, or nothing when a checkout has changes (the reason on stderr)
key() {
  local c head lines
  git -C "$src" diff --quiet HEAD 2>/dev/null || { echo "$src has changes" >&2; return 0; }
  lines="horizon $(git -C "$src" rev-parse HEAD)
rust ${RUSTUP_TOOLCHAIN:-} $(cd "$src" && rustc -V)
script $(shasum -a 256 <"${BASH_SOURCE[0]}")"
  for c in "$mod" "${deps[@]}"; do
    head=$(git -C "$c" rev-parse HEAD 2>/dev/null) || { echo "$c is not a git checkout" >&2; return 0; }
    # what is copied must be the commit: no changes, no new files, no ignored files
    [[ -z $(git -C "$c" status --porcelain --ignored -- "${mod_parts[@]}") ]] \
      || { echo "$c has changes" >&2; return 0; }
    lines="$lines
$(basename "$c") $head"
  done
  shasum -a 256 <<<"$lines" | cut -c1-16
}

# copies <checkout>'s <parts> to $stage/<its folder name> and points its API path at the game checkout
copy() {
  local from=$1 to part fresh
  to=$stage/$(basename "$from")
  fresh=$tmp/$(basename "$from")
  shift
  mkdir -p "$fresh" "$to"
  for part in "$@"; do
    [[ -e "$from/$part" ]] && cp -R "$from/$part" "$fresh/"
  done
  # the API by its place in the checkout instead of beside it
  sed -i.orig "s|path = \"\.\./horizon/crates/horizon-mod-api\"|$api|" "$fresh/Cargo.toml"
  rm -f "$fresh/Cargo.toml.orig"
  grep -q "$api" "$fresh/Cargo.toml" \
    || { echo "$from/Cargo.toml: horizon-mod-api must be the path ../horizon/crates/horizon-mod-api"; exit 1; }
  # -c: a file with the same bytes is left as it is (its time too); a changed one is written anew (the time now)
  rsync -rlc --delete --exclude=/target/ --exclude=/Cargo.lock "$fresh/" "$to/"
}

summary() { # <checkout>: "<folder> <short commit>"
  echo "$(basename "$1") $(git -C "$1" rev-parse --short=10 HEAD 2>/dev/null || echo '?')"
}
key=$(key)
cache=$stage/hmod-cache/$name
if [[ -n $key ]] && compgen -G "$cache/$key/*.hmod" >/dev/null; then
  install -m 0644 "$cache/$key"/*.hmod "$out/"
  touch "$cache/$key"
  echo "wasm $name: reused $(cd "$cache/$key" && ls) (key $key: $(summary "$mod"), horizon $(summary "$src" | cut -d' ' -f2))"
  exit 0
fi

# only what the package is made of: the mod tool refuses other files (a README, rustfmt.toml...)
copy "$mod" "${mod_parts[@]}"
for dep in "${deps[@]}"; do
  copy "$dep" "${crate_parts[@]}"
done

work=$stage/$name
# a package of an earlier build must not pass for this one
rm -f "$work"/target/horizon-mod/*.hmod
(cd "$work" && "$tool" horizon-mod build --wasm)
compgen -G "$work/target/horizon-mod/*.hmod" >/dev/null || { echo "$name: the mod tool made no .hmod"; exit 1; }
install -m 0644 "$work"/target/horizon-mod/*.hmod "$out/"
if [[ -n $key ]]; then
  mkdir -p "$cache"
  rm -rf "$cache/$key.new"
  mkdir "$cache/$key.new"
  cp "$work"/target/horizon-mod/*.hmod "$cache/$key.new/"
  rm -rf "${cache:?}/$key"
  mv "$cache/$key.new" "$cache/$key"
  # shellcheck disable=SC2012 # the keys are plain hex
  ls -t "$cache" | tail -n +4 | while read -r old; do rm -rf "${cache:?}/$old"; done
fi
if [[ -n $key ]]; then note="key $key: $(summary "$mod")"; else note="not cached: a checkout has changes"; fi
echo "wasm $name: built in $((SECONDS - started)) s ($note)"
