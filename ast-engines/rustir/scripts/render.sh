#!/usr/bin/env bash
#
# Render Rust workspace sources through rustir.
#
# Every option can also be set through its environment variable;
# command line arguments take precedence.
#
# Project specific defaults live in wrapper scripts, e.g. render-resident.sh.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RUSTIR_DIR="$(dirname "$SCRIPT_DIR")"
WORKBENCH_DIR="$(cd "$RUSTIR_DIR/../.." && pwd)"
DRIVER_DIR="$WORKBENCH_DIR/ast-engines/rustir-driver"
DRIVER_BIN="$DRIVER_DIR/target/release/rustir-driver"

TOTAL_STEPS=5

# ---------------------------------------------------------------------------
# Defaults (environment variables override, CLI arguments override both)
# ---------------------------------------------------------------------------

DEFAULT_TOOLCHAIN="nightly-2026-11-25"
DEFAULT_OUT_DIR="${TMPDIR:-/tmp}/rustir-project"
DEFAULT_CARGO_ARGS="--lib --profile test"
DEFAULT_CHECK_ARGS="--lib --profile test"
DEFAULT_RUSTFLAGS="-A non_snake_case -A non_upper_case_globals"
DEFAULT_FOLD_BELOW="200"

SOURCE_DIR="${SOURCE_DIR:-}"
PACKAGE="${RUSTIR_PACKAGE:-}"
PREFIX="${RUSTIR_PREFIX:-}"
TOOLCHAIN="${RUSTIR_TOOLCHAIN:-$DEFAULT_TOOLCHAIN}"
OUT_DIR="${OUT_DIR:-$DEFAULT_OUT_DIR}"
RENDER_DIR="${RENDER_DIR:-}"
REUSE_EDGES="${REUSE_EDGES:-0}"
RENDER_CHECK="${RENDER_CHECK:-0}"
CARGO_ARGS_STR="${RUSTIR_CARGO_ARGS:-$DEFAULT_CARGO_ARGS}"
CHECK_ARGS_STR="${RENDER_CHECK_ARGS:-$DEFAULT_CHECK_ARGS}"
RUSTFLAGS_VALUE="${RUSTIR_RUSTFLAGS:-$DEFAULT_RUSTFLAGS}"
FOLD_BELOW="${RUSTIR_FOLD_BELOW:-$DEFAULT_FOLD_BELOW}"

# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------

usage() {
    cat <<EOF
Usage: $(basename "$0") --source-dir DIR --package NAME --render-dir DIR [options]

Render the sources of a Rust workspace through rustir:
  1. check object names
  2. build rustir-driver
  3. run the compiler over the workspace and collect edges
  4. render sources
  5. optionally compile the rendered crate

Required options:
  --source-dir DIR      Directory containing the sources to render. Must lie inside
                        the Cargo workspace that contains --package.
                        [env: SOURCE_DIR]
  --package NAME        Cargo package id of the workspace member to compile.
                        [env: RUSTIR_PACKAGE]
  --render-dir DIR      Crate directory the sources are rendered into.
                        [env: RENDER_DIR]

Optional options:
  --prefix NAME         Limit edge collection to a path within the crate.
                        [env: RUSTIR_PREFIX] (default: no filter)
  --toolchain NAME      Rust toolchain used for the workspace and the render check.
                        [env: RUSTIR_TOOLCHAIN]
                        (default: $DEFAULT_TOOLCHAIN)
  --out-dir DIR         Working directory for edges and the workspace target dir.
                        [env: OUT_DIR]
                        (default: $DEFAULT_OUT_DIR)
  --cargo-args "ARGS"   Arguments passed to 'cargo check' for the workspace (space separated).
                        [env: RUSTIR_CARGO_ARGS]
                        (default: "$DEFAULT_CARGO_ARGS")
  --check-args "ARGS"   Arguments passed to 'cargo check' for the rendered crate (space separated).
                        [env: RENDER_CHECK_ARGS]
                        (default: "$DEFAULT_CHECK_ARGS")
  --rustflags "FLAGS"   RUSTFLAGS used while collecting edges.
                        [env: RUSTIR_RUSTFLAGS]
                        (default: "$DEFAULT_RUSTFLAGS")
  --fold-below LINES    Objects shorter than LINES lines with a single user are merged
                        into that user; 0 keeps every object in its own module.
                        [env: RUSTIR_FOLD_BELOW]
                        (default: $DEFAULT_FOLD_BELOW)
  --reuse-edges         Reuse an existing edges file instead of recollecting.
                        [env: REUSE_EDGES=1]
                        (default: off)
  --check               Compile the rendered crate after rendering.
                        [env: RENDER_CHECK=1]
                        (default: off)
  -h, --help            Show this help and exit.
EOF
}

die() {
    echo "error: $*" >&2
    exit 1
}

require_value() {
    [ "$2" -ge 2 ] || die "option $1 requires a value (see --help)"
}

parse_args() {
    while [ $# -gt 0 ]; do
        case "$1" in
            --source-dir)   require_value "$1" $#; SOURCE_DIR="$2";      shift 2 ;;
            --package)      require_value "$1" $#; PACKAGE="$2";         shift 2 ;;
            --prefix)       require_value "$1" $#; PREFIX="$2";          shift 2 ;;
            --toolchain)    require_value "$1" $#; TOOLCHAIN="$2";       shift 2 ;;
            --out-dir)      require_value "$1" $#; OUT_DIR="$2";         shift 2 ;;
            --render-dir)   require_value "$1" $#; RENDER_DIR="$2";      shift 2 ;;
            --cargo-args)   require_value "$1" $#; CARGO_ARGS_STR="$2";  shift 2 ;;
            --check-args)   require_value "$1" $#; CHECK_ARGS_STR="$2";  shift 2 ;;
            --rustflags)    require_value "$1" $#; RUSTFLAGS_VALUE="$2"; shift 2 ;;
            --fold-below)   require_value "$1" $#; FOLD_BELOW="$2";     shift 2 ;;
            --reuse-edges)  REUSE_EDGES=1; shift ;;
            --check)        RENDER_CHECK=1; shift ;;
            -h|--help)      usage; exit 0 ;;
            *)              usage >&2; die "unknown argument: $1" ;;
        esac
    done
}

resolve_paths() {
    [ -n "$SOURCE_DIR" ] || die "--source-dir is required (see --help)"
    [ -n "$PACKAGE" ] || die "--package is required (see --help)"
    [ -n "$RENDER_DIR" ] || die "--render-dir is required (see --help)"
    [ -d "$SOURCE_DIR" ] || die "source directory not found: $SOURCE_DIR"
    EDGES_FILE="$OUT_DIR/edges.txt"
    read -r -a CARGO_ARGS <<< "$CARGO_ARGS_STR"
    read -r -a CHECK_ARGS <<< "$CHECK_ARGS_STR"
}

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

step() {
    echo "[$1/$TOTAL_STEPS] $2"
}

rustir() {
    cargo run --quiet --manifest-path "$RUSTIR_DIR/Cargo.toml" -- "$@"
}

# ---------------------------------------------------------------------------
# Steps
# ---------------------------------------------------------------------------

check_object_names() {
    step 1 "checking object names in $SOURCE_DIR"
    rustir parse "$SOURCE_DIR" > /dev/null
}

build_driver() {
    step 2 "building rustir-driver"
    (cd "$DRIVER_DIR" && cargo build --release --quiet --target-dir "$DRIVER_DIR/target")
}

collect_edges() {
    step 3 "running the compiler over $PACKAGE with toolchain $TOOLCHAIN"
    rm -f "$EDGES_FILE"

    local stderr_log rc=0
    stderr_log=$(mktemp "$OUT_DIR/collect-edges-stderr.XXXXXX") || return
    (
        # cargo locates the enclosing workspace from any directory below it
        cd "$SOURCE_DIR" || exit $?
        export CARGO_TARGET_DIR="$OUT_DIR/workspace-target"
        cargo "+$TOOLCHAIN" clean --quiet -p "$PACKAGE" || exit $?
        RUSTC_WORKSPACE_WRAPPER="$DRIVER_BIN" \
        RUSTIR_OUT="$EDGES_FILE" \
        RUSTIR_PREFIX="$PREFIX" \
        RUSTFLAGS="$RUSTFLAGS_VALUE" \
            cargo "+$TOOLCHAIN" check -p "$PACKAGE" "${CARGO_ARGS[@]}"
    ) 2>"$stderr_log" || rc=$?

    if [ -s "$stderr_log" ] || [ "$rc" -ne 0 ]; then
        { printf 'Compiler stderr (up to 15 final lines; full log: %s):\n' "$stderr_log"
          tail -n 15 -- "$stderr_log"
        } >&2 || :
    else
        rm -f -- "$stderr_log"
    fi
    [ "$rc" -eq 0 ] || return "$rc"

    [ -s "$EDGES_FILE" ] \
        || die "the driver wrote no edges to $EDGES_FILE"
}

obtain_edges() {
    if [ "$REUSE_EDGES" = "1" ] && [ -s "$EDGES_FILE" ]; then
        step 2 "reusing $EDGES_FILE"
        step 3 "skipped"
    else
        build_driver
        collect_edges
    fi
}

render_sources() {
    step 4 "rendering sources into $RENDER_DIR/src"
    rustir render "$SOURCE_DIR" --edges "$EDGES_FILE" --out "$RENDER_DIR" --sources-only \
        --fold-below "$FOLD_BELOW"
}

check_render() {
    if [ "$RENDER_CHECK" = "1" ]; then
        step 5 "compiling $RENDER_DIR with toolchain $TOOLCHAIN"
        (cd "$RENDER_DIR" && cargo "+$TOOLCHAIN" check "${CHECK_ARGS[@]}")
    else
        step 5 "compile check skipped (use --check to enable)"
    fi
}

print_summary() {
    echo "edges:  $EDGES_FILE ($(wc -l < "$EDGES_FILE") lines)"
    echo "output: $RENDER_DIR/src ($(find "$RENDER_DIR/src" -name '*.rs' | wc -l) modules)"
}

# ---------------------------------------------------------------------------

main() {
    parse_args "$@"
    resolve_paths
    mkdir -p "$OUT_DIR"

    check_object_names
    obtain_edges
    render_sources
    check_render
    print_summary
}

main "$@"
