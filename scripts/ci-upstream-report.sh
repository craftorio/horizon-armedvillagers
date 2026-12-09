#!/usr/bin/env bash
# The verdict of the upstream watch (.github/workflows/upstream-watch.yml): the mod's checks and build against the
# newest upstream Horizon main. It writes the job summary and exits 1 when the owner must look:
# - all passed: "upstream main <commit> builds", the newest upstream commit that builds. The pin and the releases
#   stay as they are; moving the pin is the owner's step.
# - a check or the build failed: the upstream commit and the first error.
# - a mod with HORIZON_UPSTREAM_BLOCKED (it waits for upstream changes): its `calls:` line names what upstream lacks.
#   When every compile error names one of them, the mod is still blocked as known: the run passes. Any other error
#   is something new that broke: the run fails. When it builds, upstream has what it waited for: the run passes and
#   says so.
#   scripts/ci-upstream-report.sh <folder with check.log, build.log, failed, built>
set -uo pipefail

logs=${1:?usage: ci-upstream-report.sh <log folder>}
summary=${GITHUB_STEP_SUMMARY:-/dev/stdout}
blocked=HORIZON_UPSTREAM_BLOCKED

if [[ -d ../horizon/.git ]]; then
  sha=$(git -C ../horizon rev-parse HEAD)
  upstream="upstream main [${sha:0:11}](https://gitlab.com/horizon-rust/horizon/-/commit/$sha) ($(git -C ../horizon log -1 --format=%cs))"
else
  upstream="upstream main (not fetched)"
fi
pinned=$(cat HORIZON_UPSTREAM_COMMIT 2>/dev/null | cut -c1-11)
say() { printf '%s\n' "$*" >>"$summary"; }

# the logs without colours (the workflow sets CARGO_TERM_COLOR=always)
plain() { cat "$logs"/check.log "$logs"/build.log 2>/dev/null | sed -E $'s/\x1b\\[[0-9;]*[mK]//g'; }
# the compile errors, without the closing lines that only count them
errors() { plain | grep -E '^error' | grep -vE '^error: (could not compile|aborting)'; }
first_error() {
  say '```'
  plain | grep -m1 -E -A8 '^error' | head -n 12 >>"$summary"
  say '```'
}

say "## Upstream watch: $upstream"
if [[ -f $logs/built ]]; then
  say "The checks and the build pass on $upstream: the newest upstream commit that builds."
  say "The pin HORIZON_UPSTREAM_COMMIT is ${pinned:-none}. Nothing was changed or released."
  [[ -f $blocked ]] && say "**$blocked can go:** upstream now has what the mod waited for."
  exit 0
fi
if [[ ! -f $logs/failed ]]; then
  say "The run stopped before the checks (fetching the sources or the Rust): see the job log."
  exit 1
fi
if [[ -f $blocked ]]; then
  names=$(sed -n -E 's/^calls: *//p' "$blocked" | tr ' ' '|')
  unknown=$(errors | grep -vE "\`[^\`]*($names)\`")
  if [[ -n $names && -n $(errors) && -z $unknown ]]; then
    say "Still blocked as known ($blocked): every compile error names a call upstream lacks ($names)."
    exit 0
  fi
  say "**Something new broke** beside the known block ($blocked). The first new error:"
  say '```'
  printf '%s\n' "${unknown:-(no compile error found: see the job log)}" | head -n 5 >>"$summary"
  say '```'
  exit 1
fi
say "**The checks or the build fail** on $upstream (the pin is ${pinned:-none}). The first error:"
first_error
exit 1
