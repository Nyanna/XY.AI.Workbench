#!/usr/bin/env bash
export CUDA_HOME=/usr/local/cuda-13.3
export PATH="$CUDA_HOME/bin:$PATH"

exec "$(dirname "$(readlink -f "$0")")/.bin/release/resident" "$@"