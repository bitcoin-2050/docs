#!/bin/bash
# Copyright 2026 Mounir R'Quiba
# SPDX-License-Identifier: Apache-2.0
#
# Shows the site built by build.sh, on this machine only: http://localhost:4672
set -euo pipefail
cd "$(dirname "$0")"
exec python3 -m http.server "${PORT:-4672}" --bind 127.0.0.1 --directory site
