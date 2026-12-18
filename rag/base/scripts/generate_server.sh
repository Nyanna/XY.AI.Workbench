#!/bin/bash
set -euo pipefail

base_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
repo_dir=$(cd -- "$base_dir/../.." && pwd)

export PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH="$repo_dir/codegen/src"

mkdir -p -- "$base_dir/.bin"
out_dir=$(mktemp -d -- "$base_dir/.bin/rag-openapi.XXXXXX")
trap 'rm -rf -- "$out_dir"' EXIT

python3 -m xy.cgen \
    --schema "$base_dir/openapi.yaml" \
    --out "$out_dir" \
    --language rust \
    --base-package openapi

cp -R -- "$out_dir/openapi" "$base_dir/src/"
