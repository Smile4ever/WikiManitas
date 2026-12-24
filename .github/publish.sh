#!/usr/bin/env bash
# Puts what is in the folder `packages` on the release page. Needs GH_TOKEN and, for `new`, notes.md.
# publish.sh new <version>    makes the release
# publish.sh add <version>    adds packages to it
set -euo pipefail
what=$1 version=$2

# Packages arrive in folders; on the release page they stand next to each other.
mkdir -p packages
find packages -mindepth 2 -type f -exec mv -t packages {} +
if [ -z "$(ls -p packages | grep -v / || true)" ]; then
  echo "::warning::There are no packages to publish"
  exit "$([ "$what" = add ] && echo 0 || echo 1)"
fi

# These two files are about all packages, so the new ones are added to what is there.
if [ "$what" = add ]; then
  gh release download "$version" --pattern SHA256SUMS --pattern latest.json
fi

# What the app reads to install a new version. Without signatures people download it themselves.
if ls packages/*.sig > /dev/null 2>&1; then
  node .github/latest.mjs "$version" packages "https://github.com/$GITHUB_REPOSITORY/releases/download/$version"
  rm packages/*.sig
elif [ "$what" = new ]; then
  echo "::warning::No secret UPDATE_KEY: the app cannot install this version by itself"
fi

touch SHA256SUMS
for f in packages/*; do
  [ -f "$f" ] || continue
  name=$(basename "$f")
  sum=$(sha256sum < "$f" | cut -d ' ' -f 1)
  # A package that is built again replaces the old one.
  awk -v n="$name" 'substr($0, 67) != n' SHA256SUMS > rest
  { cat rest; echo "$sum  $name"; } | sort -k 2 > SHA256SUMS
done

mapfile -t files < <(find packages -maxdepth 1 -type f; echo SHA256SUMS; [ ! -f latest.json ] || echo latest.json)
printf '%s\n' "${files[@]}"
if [ "$what" = new ]; then
  gh release create "$version" "${files[@]}" --target "$GITHUB_SHA" --title "WikiManitas $version" --notes-file notes.md
else
  gh release upload "$version" "${files[@]}" --clobber
fi
