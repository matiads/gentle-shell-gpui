#!/usr/bin/env bash
# Bring this fork up to the latest Gentle Shell GPUI release.
#
#   scripts/update-upstream.sh --check   say what would come in, change nothing
#   scripts/update-upstream.sh           fetch, fast-forward main, rebase this branch
#
# `main` mirrors upstream and is never committed to; our work lives on
# mati/ssh-mux (see FORK.md). After an update, build and test:
#   cargo test -p pi-rpc --lib && cargo build --release -p gentle-shell-gpui
set -euo pipefail

upstream_url="https://github.com/Gentleman-Programming/gentle-shell-gpui.git"
cd "$(dirname "$0")/.."

git remote get-url upstream >/dev/null 2>&1 || git remote add upstream "$upstream_url"

git fetch upstream --tags --prune --quiet

if [ "${1:-}" = "--check" ]; then
  echo "upstream/main is at $(git rev-parse --short upstream/main); this checkout at $(git rev-parse --short HEAD)"
  incoming=$(git log --oneline HEAD..upstream/main)
  if [ -z "$incoming" ]; then
    echo "nothing new."
  else
    echo "incoming:"
    echo "$incoming"
  fi
  exit 0
fi

start_branch=$(git symbolic-ref --quiet --short HEAD)
if [ -n "$(git status --porcelain)" ]; then
  echo "the working tree has changes: commit or stash them first." >&2
  exit 1
fi

# main is upstream's mirror: it only ever fast-forwards.
git switch --quiet main
if git merge --ff-only --quiet upstream/main; then
  origin="$(git remote get-url origin)"
  if [ "$origin" != "$(git remote get-url upstream)" ]; then
    git push --quiet origin main || echo "note: could not push main to origin (your fork); push it yourself." >&2
  fi
else
  echo "main has commits of its own and cannot fast-forward to upstream/main." >&2
  echo "move them to a branch: git branch keep/main main && git reset --hard upstream/main" >&2
  exit 1
fi

if [ "$start_branch" != "main" ]; then
  git switch --quiet "$start_branch"
  if ! git rebase main; then
    echo >&2
    echo "conflict above: resolve it, git add the files, git rebase --continue" >&2
    echo "(or git rebase --abort to stay where you were)." >&2
    exit 1
  fi
fi

echo
echo "on $start_branch at $(git rev-parse --short HEAD). Our delta over upstream/main:"
git diff --stat upstream/main...HEAD
echo
echo "Next: cargo test -p pi-rpc --lib && cargo build --release -p gentle-shell-gpui"
