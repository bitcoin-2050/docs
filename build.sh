#!/bin/bash
# Copyright 2026 Mounir R'Quiba
# SPDX-License-Identifier: Apache-2.0
#
# Builds the site in site/. See it with ./preview.sh.
#
# mdBook writes the pages in target/book, then site-builder gives each its address, its title, its menu
# and its colours, and checks every link. mdBook is found in MDBOOK, or in the PATH.
set -euo pipefail
cd "$(dirname "$0")"

mdbook_version=0.5.4
mdbook=${MDBOOK:-mdbook}
if [ "$("$mdbook" --version)" != "mdbook v$mdbook_version" ]; then
  echo "build.sh: mdBook $mdbook_version is needed: cargo install mdbook --version $mdbook_version --locked" >&2
  exit 1
fi

"$mdbook" build
cargo run --quiet --release -p bitcoin2050-docs-site-builder -- guide target/book theme/static site
