#!/bin/bash
# Copyright 2026 Mounir R'Quiba
# SPDX-License-Identifier: Apache-2.0
#
# Everything that must pass before a page is published: the code of the site, every link, every
# example, and the wording.
set -euo pipefail
cd "$(dirname "$0")"

cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
# The build stops at a link that leads nowhere.
./build.sh
# The detector of bad addresses of the clang of Apple does not start on macOS 26. That of LLVM does.
llvm_clang=/opt/homebrew/opt/llvm/bin/clang
if [ -z "${EXAMPLES_CC:-}" ] && [ -x "$llvm_clang" ]; then
  export EXAMPLES_CC=$llvm_clang
fi
# The node whose commands the guide shows, built with the settings of its own repository.
if [ -z "${NODE_PROGRAMS:-}" ]; then
  (cd ../node && cargo build --bins)
fi
cargo test --workspace

# The maintainer's own list of words, when it is beside the repository.
wording_check=../tools/checks/words.sh
if [ -f "$wording_check" ]; then
  bash "$wording_check" "$(basename "$PWD")"
fi
