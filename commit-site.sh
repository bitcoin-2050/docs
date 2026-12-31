#!/bin/bash
# Copyright 2026 Mounir R'Quiba
# SPDX-License-Identifier: Apache-2.0
#
#   commit-site.sh <directory of the site>
#
# Puts a directory in one commit of the branch gh-pages of the repository you are in. The files of the
# branch you work on are not touched, and nothing is sent.
set -euo pipefail

if [ $# -ne 1 ] || [ ! -d "$1" ]; then
  echo "usage: commit-site.sh <directory of the site>" >&2
  exit 1
fi
site=$1
branch=refs/heads/gh-pages

# The author is the one that this repository names, whatever the environment says.
unset GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL EMAIL
if ! git config user.name >/dev/null || ! git config user.email >/dev/null; then
  echo "commit-site.sh: this repository names no author: set user.name and user.email" >&2
  exit 1
fi

# An index of its own.
git_directory=$(git rev-parse --absolute-git-dir)
temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT
site_git() {
  GIT_INDEX_FILE="$temporary/index" git -C "$site" --git-dir="$git_directory" --work-tree=. "$@"
}
site_git add --all --force .
tree=$(site_git write-tree)

parent=()
if git show-ref --quiet --verify "$branch"; then
  if [ "$(git rev-parse "$branch^{tree}")" = "$tree" ]; then
    echo "the site has not changed"
    exit 0
  fi
  parent=(-p "$branch")
fi
message="Publish the guide of $(git rev-parse --short HEAD)"
commit=$(git commit-tree "$tree" ${parent[@]+"${parent[@]}"} -m "$message")
git update-ref "$branch" "$commit"
echo "$(git rev-parse --short "$commit") is ready on gh-pages, and not sent"
