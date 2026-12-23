#!/bin/bash
set -euo pipefail

export PYTHONDONTWRITEBYTECODE=1

PKG="xy.ai.conscious.connector.openapi.gemini"
PKG_BATCH="xy.ai.conscious.connector.openapi.gemini_batch"

clear
PYTHONPATH=src python3 -m xy.cgen --schema ../libs/openapi/filters/gemini.filtered.yaml --out ../connector/src --base-package "$PKG"
PYTHONPATH=src python3 -m xy.cgen --schema ../libs/openapi/filters/gemini-batch.filtered.yaml --out ../connector/src --base-package "$PKG_BATCH"

"$(dirname "$0")/pack-jar.sh" "$PKG" openai-connector.jar ../connector/.bin
"$(dirname "$0")/pack-jar.sh" "$PKG_BATCH" openai-connector.jar ../connector/.bin
