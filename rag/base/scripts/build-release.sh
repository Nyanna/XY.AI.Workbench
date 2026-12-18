#!/bin/sh
set -eu

CDPATH= cd -- "$(dirname -- "$0")/.."
cargo build --locked --release --bin xyrag --target-dir .bin

printf '\nBuild directory: %s/.bin/release\nStart the server there with: ./xyrag --server\n' "$(pwd)"
