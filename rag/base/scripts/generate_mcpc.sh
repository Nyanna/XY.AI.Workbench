#!/bin/bash
set -euo pipefail

base_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
repo_dir=$(cd -- "$base_dir/../.." && pwd)

export PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH="$repo_dir/codegen/src"

python3 -m xy.cgen \
    --schema "$base_dir/openapi.yaml" \
    --out "$repo_dir/mcpc/src" \
    --language python \
    --base-package xy.ai.mcpc.tools.rag.openapi
