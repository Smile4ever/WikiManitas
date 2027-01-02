#!/usr/bin/env bash
# Says whether the packages of this run get signed: signing.sh windows|macos. Writes sign=true or sign=false for the
# workflow. No secrets is fine, then everything goes on unsigned. Only some of them is a mistake, and stops the build.
set -euo pipefail

case $1 in
  windows) names=(SIGNPATH_API_TOKEN SIGNPATH_ORGANIZATION_ID) ;;
  macos) names=(APPLE_CERTIFICATE APPLE_CERTIFICATE_PASSWORD APPLE_API_ISSUER APPLE_API_KEY APPLE_API_KEY_P8) ;;
  *) echo "::error::Unknown system: $1"; exit 1 ;;
esac

decide() {
  echo "sign=$1" >> "$GITHUB_OUTPUT"
  echo "::notice::$2"
  exit 0
}

missing=()
for name in "${names[@]}"; do
  [ -n "${!name:-}" ] || missing+=("$name")
done
if [ ${#missing[@]} -eq ${#names[@]} ]; then
  decide false "Not signed for $1: this run has no secrets for it"
elif [ ${#missing[@]} -gt 0 ]; then
  echo "::error::Signing for $1 is set up halfway. Missing secrets: ${missing[*]}"
  exit 1
fi
[ "$1" = windows ] || decide true "Signing for $1"

# Somebody has to approve each signature for Windows, so only ask for a release: a version whose heading in the
# changelog has a date, and that has no tag yet. When a job of the release itself runs again, its tag is on this commit.
version=$(node -p "require('./src-tauri/tauri.conf.json').version")
heading=$(grep -m1 -F "## $version " CHANGELOG.md || true)
if [ -z "$heading" ] || grep -qi "not released" <<< "$heading"; then
  decide false "Not signed for Windows: $version is not released yet"
fi
tag=$(git ls-remote origin "refs/tags/$version" | cut -f 1)
if [ -n "$tag" ] && [ "$tag" != "$GITHUB_SHA" ]; then
  decide false "Not signed for Windows: $version is already released"
fi
decide true "Signing $version for Windows: approve two requests at https://app.signpath.io"
