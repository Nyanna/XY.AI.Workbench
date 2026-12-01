#!/usr/bin/env bash
#
# Render the resident module of xy-ai-resident through rustir.
#
# Sets the project specific defaults and delegates to render.sh. Environment
# variables and command line arguments override the defaults as in render.sh.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUSTIR_DIR="$(dirname "$SCRIPT_DIR")"
WORKBENCH_DIR="$(cd "$RUSTIR_DIR/../.." && pwd)"

export SOURCE_DIR="${SOURCE_DIR:-$WORKBENCH_DIR/rag/resident/src/resident}"
export RUSTIR_PACKAGE="${RUSTIR_PACKAGE:-xy-ai-resident}"
export RUSTIR_PREFIX="${RUSTIR_PREFIX:-resident}"
export RENDER_DIR="${RENDER_DIR:-$RUSTIR_DIR/testrag}"

exec "$SCRIPT_DIR/render.sh" "$@"
