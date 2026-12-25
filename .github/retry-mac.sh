#!/usr/bin/env bash
# GitHub gives up after a quarter of an hour when it has no Mac free. This starts that build again until a Mac takes it.
# Only for a run that made a release, and only if the build never started: a build that fails is not tried again.
# retry-mac.sh <run>    needs GH_TOKEN, and GH_REPO outside a checkout
set -euo pipefail
run=$1
pause=${PAUSE:-600} poll=${POLL:-60}
end=$((SECONDS + ${HOURS:-5} * 3600))

# The state of the run, whether it made a release, and the id, result and number of steps of the build for macOS.
look() {
  gh run view "$run" --json status,jobs --jq '[.status,
    ([.jobs[] | select(.name | startswith("Publish release")) | .conclusion][0] // "-"),
    ([.jobs[] | select(.name == "macOS / Build")][0] | (.databaseId // "-"), (.conclusion // "-"), (.steps // [] | length))]
    | map(tostring) | join(" ")'
}

while [ "$SECONDS" -lt "$end" ]; do
  # A question that fails is asked again later.
  read -r status release job result steps < <(look || echo "unknown - - - 0") || true
  if [ "$status" != completed ]; then
    sleep "$poll"
    continue
  fi
  if [ "$release" != success ]; then
    echo "This run made no release"
    exit 0
  elif [ "$result" = success ]; then
    echo "The package for macOS is built"
    exit 0
  elif [ "$result" != cancelled ] || [ "$steps" != 0 ]; then
    echo "::warning::The build for macOS ended with '$result' after it started, so it is not tried again"
    exit 0
  fi
  echo "GitHub had no Mac. Trying again in $pause seconds."
  sleep "$pause"
  # The jobs that need this one, such as adding the package to the release, run again with it.
  gh run rerun "$run" --job "$job" || echo "Starting it again did not work"
  sleep "$poll"
done
echo "::warning::Still no Mac. Choose 'Re-run failed jobs' in run $run later"
exit 1
