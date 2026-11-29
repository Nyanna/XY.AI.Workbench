Das Script `/home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh` muss angepasst werden.
Alle spezifischen Parameter und werte muss in Argumente mit gleichem Default. Ein Beispiel: sowohl Packaga ID "xy-ai-resident", als auch das Argument "--rag-dir" sind spezifisch für das Demoprojekt. Das Script soll das Rendering beliebiger Projekte erlauben.
SystemInit:  id=7453c5f6-edcd-4f0b-80ea-64b0d43ede3d, cwd=/home/user/xyan/xy.ai.workbench/ast-engines/rustir, model=claude-sonnet-5-5
Text:
 Ich lese zuerst das Script.
Control Request:
```yaml
id: 9cff-d0-0
toolName: read_file
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
  reason: "Aktuellen Inhalt von render.sh lesen, um projektspezifische Werte zu identifizieren."
```
/answer 9cff-d0-0 allow
Thinking:
Das Script ist weitgehend parametrisiert; fest verdrahtet bleiben noch die Package-ID und die Cargo-Argumente des Render-Checks sowie Texte zum Demoprojekt. Ich ergänze dafür Argumente mit den bisherigen Werten als Default.


ReasoningToken: 528
Control Request:
```yaml
id: 9cff-d1-0
toolName: write
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    mode: replace
    content: |
      #!/usr/bin/env bash
      #
      # Render a module of a Rust workspace into rustir sources.
      #
      # Every option can also be set through its environment variable;
      # command line arguments take precedence.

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

      DEFAULT_RAG_DIR="$WORKBENCH_DIR/rag/resident"
      DEFAULT_PACKAGE="xy-ai-resident"
      DEFAULT_PREFIX="resident"
      DEFAULT_TOOLCHAIN="nightly-2026-11-25"
      DEFAULT_OUT_DIR="${TMPDIR:-/tmp}/rustir-resident"
      DEFAULT_RENDER_DIR="$RUSTIR_DIR/testrag"
      DEFAULT_CARGO_ARGS="--lib --profile test"
      DEFAULT_CHECK_ARGS="--lib --profile test"
      DEFAULT_RUSTFLAGS="-A non_snake_case -A non_upper_case_globals"

      RAG_DIR="${RAG_DIR:-$DEFAULT_RAG_DIR}"
      SOURCE_DIR="${SOURCE_DIR:-}" # default depends on RAG_DIR, resolved after parsing
      PACKAGE="${RAG_PACKAGE:-$DEFAULT_PACKAGE}"
      PREFIX="${RUSTIR_PREFIX:-$DEFAULT_PREFIX}"
      TOOLCHAIN="${RAG_TOOLCHAIN:-$DEFAULT_TOOLCHAIN}"
      OUT_DIR="${OUT_DIR:-$DEFAULT_OUT_DIR}"
      RENDER_DIR="${RENDER_DIR:-$DEFAULT_RENDER_DIR}"
      REUSE_EDGES="${REUSE_EDGES:-0}"
      RENDER_CHECK="${RENDER_CHECK:-0}"
      CARGO_ARGS_STR="${RAG_CARGO_ARGS:-$DEFAULT_CARGO_ARGS}"
      CHECK_ARGS_STR="${RENDER_CHECK_ARGS:-$DEFAULT_CHECK_ARGS}"
      RUSTFLAGS_VALUE="${RUSTIR_RUSTFLAGS:-$DEFAULT_RUSTFLAGS}"

      # ---------------------------------------------------------------------------
      # CLI
      # ---------------------------------------------------------------------------

      usage() {
          cat <<EOF
      Usage: $(basename "$0") [options]

      Render the sources of a Rust workspace through rustir:
        1. check object names
        2. build rustir-driver
        3. run the compiler over the workspace and collect edges
        4. render sources
        5. optionally compile the rendered crate

      Options:
        --rag-dir DIR         Path to the workspace to analyse.
                              [env: RAG_DIR]
                              (default: $DEFAULT_RAG_DIR)
        --source-dir DIR      Directory containing the sources to render.
                              [env: SOURCE_DIR]
                              (default: <rag-dir>/src/resident)
        --package NAME        Cargo package id of the workspace member to compile.
                              [env: RAG_PACKAGE]
                              (default: $DEFAULT_PACKAGE)
        --prefix NAME         Object name prefix the driver records edges for.
                              [env: RUSTIR_PREFIX]
                              (default: $DEFAULT_PREFIX)
        --toolchain NAME      Rust toolchain used for the workspace and the render check.
                              [env: RAG_TOOLCHAIN]
                              (default: $DEFAULT_TOOLCHAIN)
        --out-dir DIR         Working directory for edges and the workspace target dir.
                              [env: OUT_DIR]
                              (default: $DEFAULT_OUT_DIR)
        --render-dir DIR      Crate directory the sources are rendered into.
                              [env: RENDER_DIR]
                              (default: $DEFAULT_RENDER_DIR)
        --cargo-args "ARGS"   Arguments passed to 'cargo check' for the workspace (space separated).
                              [env: RAG_CARGO_ARGS]
                              (default: "$DEFAULT_CARGO_ARGS")
        --check-args "ARGS"   Arguments passed to 'cargo check' for the rendered crate (space separated).
                              [env: RENDER_CHECK_ARGS]
                              (default: "$DEFAULT_CHECK_ARGS")
        --rustflags "FLAGS"   RUSTFLAGS used while collecting edges.
                              [env: RUSTIR_RUSTFLAGS]
                              (default: "$DEFAULT_RUSTFLAGS")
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
                  --rag-dir)      require_value "$1" $#; RAG_DIR="$2";         shift 2 ;;
                  --source-dir)   require_value "$1" $#; SOURCE_DIR="$2";      shift 2 ;;
                  --package)      require_value "$1" $#; PACKAGE="$2";         shift 2 ;;
                  --prefix)       require_value "$1" $#; PREFIX="$2";          shift 2 ;;
                  --toolchain)    require_value "$1" $#; TOOLCHAIN="$2";       shift 2 ;;
                  --out-dir)      require_value "$1" $#; OUT_DIR="$2";         shift 2 ;;
                  --render-dir)   require_value "$1" $#; RENDER_DIR="$2";      shift 2 ;;
                  --cargo-args)   require_value "$1" $#; CARGO_ARGS_STR="$2";  shift 2 ;;
                  --check-args)   require_value "$1" $#; CHECK_ARGS_STR="$2";  shift 2 ;;
                  --rustflags)    require_value "$1" $#; RUSTFLAGS_VALUE="$2"; shift 2 ;;
                  --reuse-edges)  REUSE_EDGES=1; shift ;;
                  --check)        RENDER_CHECK=1; shift ;;
                  -h|--help)      usage; exit 0 ;;
                  *)              usage >&2; die "unknown argument: $1" ;;
              esac
          done
      }

      resolve_paths() {
          SOURCE_DIR="${SOURCE_DIR:-$RAG_DIR/src/resident}"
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
          (
              cd "$RAG_DIR"
              export CARGO_TARGET_DIR="$OUT_DIR/rag-target"
              cargo "+$TOOLCHAIN" clean --quiet -p "$PACKAGE"
              RUSTC_WORKSPACE_WRAPPER="$DRIVER_BIN" \
              RUSTIR_OUT="$EDGES_FILE" \
              RUSTIR_PREFIX="$PREFIX" \
              RUSTFLAGS="$RUSTFLAGS_VALUE" \
                  cargo "+$TOOLCHAIN" check -p "$PACKAGE" "${CARGO_ARGS[@]}"
          )
          [ -s "$EDGES_FILE" ] \
              || die "the driver wrote no edges to $EDGES_FILE (check --prefix, currently '$PREFIX')"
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
          rustir render "$SOURCE_DIR" --edges "$EDGES_FILE" --out "$RENDER_DIR" --sources-only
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
  reason: "render.sh aktualisieren: hartkodierte Package-ID und Check-Argumente als Argumente mit gleichem Default ergänzen und demospezifische Texte neutralisieren."
```
/answer 9cff-d1-0 allow
Control Request:
```yaml
id: 9cff-dc-0
toolName: list
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench
    pattern: (edges|conflicts).*\.(tsv|txt)$|\.tsv$
  reason: Locate edges files used by the testrag render
```
/answer 9cff-dc-0 allow
"--rag-dir" ist immernoch falsch benannt.