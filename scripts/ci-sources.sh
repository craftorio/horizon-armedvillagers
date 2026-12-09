#!/usr/bin/env bash
# Fetches what the WebAssembly build needs beside this checkout, each at its pinned commit (the release workflow
# runs it; it works the same beside a fresh clone on any machine):
#   ../horizon         upstream Horizon (gitlab.com/horizon-rust/horizon, public) at HORIZON_UPSTREAM_COMMIT
#   ../horizon-<name>  each crate that Cargo.toml names by path, from github.com/craftorio/horizon-<name>, at the
#                      commit in HORIZON_<NAME>_COMMIT (horizon-ui: HORIZON_UI_COMMIT)
# The GitHub releases are for the community, so they are built against plain upstream Horizon. A package built
# against our fork (HORIZON_COMMIT) calls the fork's own functions, and upstream refuses it. Our own server builds
# the mods from our fork itself (craftorio-launcher's horizon-release); this script is not used there.
# With HORIZON_UPSTREAM=latest (the upstream watch, .github/workflows/upstream-watch.yml) ../horizon is the newest
# commit of upstream main instead of the pin, and the crates are not asked to pin it.
# Only the pinned commit is fetched (depth 1). A folder that is already there must be at its pinned commit; this
# script never changes a checkout it did not make.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
parent=$(dirname "$repo")
horizon_url=https://gitlab.com/horizon-rust/horizon.git

# reads a pin file of <checkout>
pin() {
  local file=$1/$2 sha
  [[ -f $file ]] || { echo "$file: no such pin file" >&2; exit 1; }
  sha=$(tr -d '[:space:]' <"$file")
  [[ $sha =~ ^[0-9a-f]{40}$ ]] || { echo "$file: not a full commit sha: $sha" >&2; exit 1; }
  echo "$sha"
}

# <url> <commit or branch> <folder>
fetch() {
  local url=$1 commit=$2 dir=$3 have
  if [[ -e $dir/.git && $commit == main ]]; then
    echo "$dir is there already: the watch needs a fresh upstream main" >&2
    exit 1
  elif [[ -e $dir/.git ]]; then
    have=$(git -C "$dir" rev-parse HEAD)
    [[ $have == "$commit" ]] || { echo "$dir is at $have, the pin is $commit" >&2; exit 1; }
    echo "$dir: at $commit already"
    return
  fi
  echo "$dir: fetching $url at $commit"
  mkdir -p "$dir"
  git -C "$dir" init -q
  git -C "$dir" fetch -q --depth 1 "$url" "$commit"
  git -C "$dir" -c advice.detachedHead=false checkout -q FETCH_HEAD
  # One old time on every file: Cargo then takes the cached build of this commit as fresh (a new clone's files
  # are newer than the cached fingerprints, and Cargo would build all of Horizon's path crates again). Safe only
  # because the workflow restores a cache made with the same pins.
  find "$dir" -path "$dir/.git" -prune -o -exec touch -h -t 200001010000 {} +
}

# the crates from checkouts beside <checkout> (path = "../horizon-<name>"), as scripts/wasm-build.sh finds them
crates() {
  sed -n -E 's|.*path = "\.\./(horizon-[A-Za-z0-9_-]+)".*|\1|p' "$1/Cargo.toml" | sort -u
}

if [[ ${HORIZON_UPSTREAM:-pin} == latest ]]; then
  fetch "$horizon_url" main "$parent/horizon"
  horizon=$(git -C "$parent/horizon" rev-parse HEAD)
  echo "upstream main is $horizon"
else
  horizon=$(pin "$repo" HORIZON_UPSTREAM_COMMIT)
  fetch "$horizon_url" "$horizon" "$parent/horizon"
fi

done_crates=" "
todo=$(crates "$repo")
while [[ -n $todo ]]; do
  next=""
  for name in $todo; do
    [[ $done_crates == *" $name "* ]] && continue
    file=$(echo "$name" | tr 'a-z-' 'A-Z_')_COMMIT
    fetch "https://github.com/craftorio/$name.git" "$(pin "$repo" "$file")" "$parent/$name"
    # the crate must be built against the same Horizon as the mod (the watch tries it on upstream main as it is)
    [[ ${HORIZON_UPSTREAM:-pin} == latest || $(pin "$parent/$name" HORIZON_UPSTREAM_COMMIT) == "$horizon" ]] \
      || { echo "$name: its HORIZON_UPSTREAM_COMMIT is not $horizon" >&2; exit 1; }
    done_crates="$done_crates$name "
    next="$next $(crates "$parent/$name")"
  done
  todo=$(echo "$next" | xargs)
done
