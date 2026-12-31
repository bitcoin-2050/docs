#!/bin/bash
# Copyright 2026 Mounir R'Quiba
# SPDX-License-Identifier: Apache-2.0
#
# Checks everything, then puts the site in one commit of the branch gh-pages, which GitHub Pages serves.
# It sends nothing: to publish, look at the commit, then `git push origin main gh-pages`.
set -euo pipefail
cd "$(dirname "$0")"

if [ -n "$(git status --porcelain)" ]; then
  echo "publish.sh: commit your changes first: a site is made from a commit" >&2
  exit 1
fi
./check.sh
if grep -rlq 'class="planned"' site --include='*.html'; then
  echo "publish.sh: SUMMARY.md still has pages to write" >&2
  exit 1
fi
./commit-site.sh site
