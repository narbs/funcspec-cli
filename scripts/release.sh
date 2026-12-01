#!/usr/bin/env bash
# Cut a release: bump the workspace version, commit, tag, push.
# Pushing the tag triggers .github/workflows/release.yml (binaries + Homebrew tap).
#
# Usage: scripts/release.sh <patch|minor|major> "<tag message>"
#   YES=1 skips the confirmation prompt before pushing.
set -euo pipefail

bump="${1:-}"
msg="${2:-}"
if [[ ! "$bump" =~ ^(patch|minor|major)$ || -z "$msg" ]]; then
  echo "usage: $0 <patch|minor|major> \"<tag message>\"" >&2
  exit 2
fi

cd "$(git rev-parse --show-toplevel)"

# Preconditions: on main, clean tree, up to date with origin.
branch="$(git rev-parse --abbrev-ref HEAD)"
[[ "$branch" == "main" ]] || { echo "error: must be on main (on $branch)" >&2; exit 1; }
[[ -z "$(git status --porcelain)" ]] || { echo "error: working tree not clean" >&2; exit 1; }
git fetch -q origin main
[[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] \
  || { echo "error: main is not in sync with origin/main" >&2; exit 1; }

# The workspace version is the only top-level `version = ` line in Cargo.toml.
current="$(sed -nE 's/^version = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' Cargo.toml)"
[[ -n "$current" ]] || { echo "error: could not read version from Cargo.toml" >&2; exit 1; }
IFS=. read -r major minor patch <<<"$current"
case "$bump" in
  patch) patch=$((patch + 1)) ;;
  minor) minor=$((minor + 1)); patch=0 ;;
  major) major=$((major + 1)); minor=0; patch=0 ;;
esac
next="$major.$minor.$patch"
tag="v$next"

git rev-parse -q --verify "refs/tags/$tag" >/dev/null && { echo "error: tag $tag already exists" >&2; exit 1; }

echo "Releasing $current -> $next"
sed -i.bak -E \
  -e "s/^version = \"$current\"$/version = \"$next\"/" \
  -e "s/^(funcspec-client = \{.*version = \"=)$current(\".*)$/\1$next\2/" \
  Cargo.toml && rm -f Cargo.toml.bak
# funcspec-cli pins funcspec-client to the exact same version for crates.io.
grep -qE "^funcspec-client = \{.*version = \"=$next\"" Cargo.toml \
  || { echo "error: failed to bump the funcspec-client version in Cargo.toml" >&2; exit 1; }

# Refresh Cargo.lock and make sure everything still passes before tagging.
make check

git add Cargo.toml Cargo.lock
git commit -q -m "chore(release): $tag"
git tag -a "$tag" -m "$msg"

echo
git log --oneline -1
echo "Tag $tag: $msg"
if [[ "${YES:-}" != "1" ]]; then
  read -r -p "Push main and $tag (publishes the release)? [y/N] " ans
  if [[ ! "$ans" =~ ^[Yy]$ ]]; then
    echo "Not pushed. To undo: git tag -d $tag && git reset --hard HEAD~1"
    exit 1
  fi
fi

git push -q origin main
git push -q origin "$tag"
echo "Pushed. Release workflow: gh run list --workflow release.yml --limit 1"
