Entferne die Projektspezifischen Default in `/home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh` und lagere sie in einen Aufruf in ein separates Script aus "render-resident.sh".
SystemInit:  id=c8d328ff-aa33-4e2d-b7a6-001b50a35fdb, cwd=/home/user/xyan/xy.ai.workbench/ast-engines/rustir, model=claude-sonnet-5-5
Control Request:
```yaml
id: d713-b3-0
toolName: read_file
arguments:
  items:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
  reason: Read render.sh to identify project-specific defaults to extract
```
/answer d713-b3-0 allow
ReasoningToken: 1012
Control Request:
```yaml
id: d713-b4-0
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

      DEFAULT_OUT_DIR="${TMPDIR:-/tmp}/rustir-project"
      DEFAULT_FOLD_BELOW="0"

      SOURCE_DIR="${SOURCE_DIR:-}"
      PACKAGE="${RUSTIR_PACKAGE:-}"
      PREFIX="${RUSTIR_PREFIX:-}"
      TOOLCHAIN="${RUSTIR_TOOLCHAIN:-}"
      OUT_DIR="${OUT_DIR:-$DEFAULT_OUT_DIR}"
      RENDER_DIR="${RENDER_DIR:-}"
      REUSE_EDGES="${REUSE_EDGES:-0}"
      RENDER_CHECK="${RENDER_CHECK:-0}"
      CARGO_ARGS_STR="${RUSTIR_CARGO_ARGS:-}"
      CHECK_ARGS_STR="${RENDER_CHECK_ARGS:-}"
      RUSTFLAGS_VALUE="${RUSTIR_RUSTFLAGS:-}"
      FOLD_BELOW="${RUSTIR_FOLD_BELOW:-$DEFAULT_FOLD_BELOW}"

      # ---------------------------------------------------------------------------
      # CLI
      # ---------------------------------------------------------------------------

      usage() {
          cat <<EOF
      Usage: $(basename "$0") --source-dir DIR --package NAME --prefix NAME --render-dir DIR [options]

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
        --prefix NAME         Object name prefix the driver records edges for.
                              [env: RUSTIR_PREFIX]
        --render-dir DIR      Crate directory the sources are rendered into.
                              [env: RENDER_DIR]

      Optional options:
        --toolchain NAME      Rust toolchain used for the workspace and the render check.
                              [env: RUSTIR_TOOLCHAIN]
                              (default: the active toolchain)
        --out-dir DIR         Working directory for edges and the workspace target dir.
                              [env: OUT_DIR]
                              (default: $DEFAULT_OUT_DIR)
        --cargo-args "ARGS"   Arguments passed to 'cargo check' for the workspace (space separated).
                              [env: RUSTIR_CARGO_ARGS]
                              (default: none)
        --check-args "ARGS"   Arguments passed to 'cargo check' for the rendered crate (space separated).
                              [env: RENDER_CHECK_ARGS]
                              (default: none)
        --rustflags "FLAGS"   RUSTFLAGS used while collecting edges.
                              [env: RUSTIR_RUSTFLAGS]
                              (default: none)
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
          [ -n "$PREFIX" ] || die "--prefix is required (see --help)"
          [ -n "$RENDER_DIR" ] || die "--render-dir is required (see --help)"
          [ -d "$SOURCE_DIR" ] || die "source directory not found: $SOURCE_DIR"
          EDGES_FILE="$OUT_DIR/edges.txt"
          TOOLCHAIN_ARG=()
          if [ -n "$TOOLCHAIN" ]; then
              TOOLCHAIN_ARG=("+$TOOLCHAIN")
          fi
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
          step 3 "running the compiler over $PACKAGE with toolchain ${TOOLCHAIN:-default}"
          rm -f "$EDGES_FILE"
          (
              # cargo locates the enclosing workspace from any directory below it
              cd "$SOURCE_DIR"
              export CARGO_TARGET_DIR="$OUT_DIR/workspace-target"
              cargo "${TOOLCHAIN_ARG[@]}" clean --quiet -p "$PACKAGE"
              RUSTC_WORKSPACE_WRAPPER="$DRIVER_BIN" \
              RUSTIR_OUT="$EDGES_FILE" \
              RUSTIR_PREFIX="$PREFIX" \
              RUSTFLAGS="$RUSTFLAGS_VALUE" \
                  cargo "${TOOLCHAIN_ARG[@]}" check -p "$PACKAGE" "${CARGO_ARGS[@]}"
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
          rustir render "$SOURCE_DIR" --edges "$EDGES_FILE" --out "$RENDER_DIR" --sources-only \
              --fold-below "$FOLD_BELOW"
      }

      check_render() {
          if [ "$RENDER_CHECK" = "1" ]; then
              step 5 "compiling $RENDER_DIR with toolchain ${TOOLCHAIN:-default}"
              (cd "$RENDER_DIR" && cargo "${TOOLCHAIN_ARG[@]}" check "${CHECK_ARGS[@]}")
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
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render-resident.sh
    mode: replace
    content: |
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
      export RUSTIR_TOOLCHAIN="${RUSTIR_TOOLCHAIN:-nightly-2026-11-25}"
      export RENDER_DIR="${RENDER_DIR:-$RUSTIR_DIR/testrag}"
      export RUSTIR_CARGO_ARGS="${RUSTIR_CARGO_ARGS:---lib --profile test}"
      export RENDER_CHECK_ARGS="${RENDER_CHECK_ARGS:---lib --profile test}"
      export RUSTIR_RUSTFLAGS="${RUSTIR_RUSTFLAGS:--A non_snake_case -A non_upper_case_globals}"
      export RUSTIR_FOLD_BELOW="${RUSTIR_FOLD_BELOW:-200}"

      exec "$SCRIPT_DIR/render.sh" "$@"
  reason: Strip project-specific defaults from render.sh and move them into the new wrapper render-resident.sh
```
/answer d713-b4-0 allow
Result Stats: id=c8d328ff-aa33-4e2d-b7a6-001b50a35fdb, total: 21307, in: 6, out: 7483, reason: 0, read: 9546, write: 13818, start: 1796118293476, end: 1796118299865, time: 6335, total: 40448, io: 0, control: 54, sent: 0, recv: 167
Ich habe die projektspezifischen Defaults aus `render.sh` entfernt und in das neue Script `render-resident.sh` verschoben. Ich habe beide Scripts nicht ausgeführt und nicht mit `bash -n` geprüft.

**`render.sh` (generisch)**
- Pflichtoptionen sind jetzt `--source-dir`, `--package`, `--prefix` und `--render-dir`. Fehlt eine davon, bricht das Script mit einer klaren Fehlermeldung ab.
- `--toolchain` ist optional. Ohne Angabe läuft `cargo` ohne `+toolchain`, also mit der aktiven Toolchain.
- Die Defaults für `--cargo-args`, `--check-args` und `--rustflags` sind leer.
- `--fold-below` steht standardmäßig auf `0`, das ist der bisherige Wert für „jedes Objekt in eigenem Modul“. `--out-dir` behält seinen generischen Default.
- Hilfetext und Schrittmeldungen sind angepasst.

**`render-resident.sh` (neu)**
- Es setzt die bisherigen Defaults als Umgebungsvariablen und ruft dann `render.sh "$@"` auf:
  - `SOURCE_DIR`: `rag/resident/src/resident`
  - `RUSTIR_PACKAGE`: `xy-ai-resident`
  - `RUSTIR_PREFIX`: `resident`
  - `RUSTIR_TOOLCHAIN`: `nightly-2026-11-25`
  - `RENDER_DIR`: `testrag`
  - `RUSTIR_CARGO_ARGS` und `RENDER_CHECK_ARGS`: `--lib --profile test`
  - `RUSTIR_RUSTFLAGS`: `-A non_snake_case -A non_upper_case_globals`
  - `RUSTIR_FOLD_BELOW`: `200`
- Die Reihenfolge der Überschreibung bleibt wie vorher: CLI-Argumente vor Umgebungsvariablen vor Defaults. `render-resident.sh --check` und `RUSTIR_FOLD_BELOW=0 render-resident.sh` funktionieren also wie bisher.

Das Tool kann keine Dateirechte setzen. Falls `render-resident.sh` nicht ausführbar ist, hilft `chmod +x scripts/render-resident.sh`. Aufrufer, die bisher `render.sh` ohne Argumente genutzt haben, müssen auf `render-resident.sh` umgestellt werden.
Ich denke die drei sind nicht Projektspezifisch und notwendige Defaults:

export RUSTIR_CARGO_ARGS="${RUSTIR_CARGO_ARGS:---lib --profile test}"
export RENDER_CHECK_ARGS="${RENDER_CHECK_ARGS:---lib --profile test}"
export RUSTIR_RUSTFLAGS="${RUSTIR_RUSTFLAGS:--A non_snake_case -A non_upper_case_globals}"
SystemInit:  id=c8d328ff-aa33-4e2d-b7a6-001b50a35fdb, cwd=/home/user/xyan/xy.ai.workbench/ast-engines/rustir, model=claude-sonnet-5-5
ReasoningToken: 138
Control Request:
```yaml
id: d713-b5-0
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

      DEFAULT_OUT_DIR="${TMPDIR:-/tmp}/rustir-project"
      DEFAULT_CARGO_ARGS="--lib --profile test"
      DEFAULT_CHECK_ARGS="--lib --profile test"
      DEFAULT_RUSTFLAGS="-A non_snake_case -A non_upper_case_globals"
      DEFAULT_FOLD_BELOW="0"

      SOURCE_DIR="${SOURCE_DIR:-}"
      PACKAGE="${RUSTIR_PACKAGE:-}"
      PREFIX="${RUSTIR_PREFIX:-}"
      TOOLCHAIN="${RUSTIR_TOOLCHAIN:-}"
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
      Usage: $(basename "$0") --source-dir DIR --package NAME --prefix NAME --render-dir DIR [options]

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
        --prefix NAME         Object name prefix the driver records edges for.
                              [env: RUSTIR_PREFIX]
        --render-dir DIR      Crate directory the sources are rendered into.
                              [env: RENDER_DIR]

      Optional options:
        --toolchain NAME      Rust toolchain used for the workspace and the render check.
                              [env: RUSTIR_TOOLCHAIN]
                              (default: the active toolchain)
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
          [ -n "$PREFIX" ] || die "--prefix is required (see --help)"
          [ -n "$RENDER_DIR" ] || die "--render-dir is required (see --help)"
          [ -d "$SOURCE_DIR" ] || die "source directory not found: $SOURCE_DIR"
          EDGES_FILE="$OUT_DIR/edges.txt"
          TOOLCHAIN_ARG=()
          if [ -n "$TOOLCHAIN" ]; then
              TOOLCHAIN_ARG=("+$TOOLCHAIN")
          fi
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
          step 3 "running the compiler over $PACKAGE with toolchain ${TOOLCHAIN:-default}"
          rm -f "$EDGES_FILE"
          (
              # cargo locates the enclosing workspace from any directory below it
              cd "$SOURCE_DIR"
              export CARGO_TARGET_DIR="$OUT_DIR/workspace-target"
              cargo "${TOOLCHAIN_ARG[@]}" clean --quiet -p "$PACKAGE"
              RUSTC_WORKSPACE_WRAPPER="$DRIVER_BIN" \
              RUSTIR_OUT="$EDGES_FILE" \
              RUSTIR_PREFIX="$PREFIX" \
              RUSTFLAGS="$RUSTFLAGS_VALUE" \
                  cargo "${TOOLCHAIN_ARG[@]}" check -p "$PACKAGE" "${CARGO_ARGS[@]}"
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
          rustir render "$SOURCE_DIR" --edges "$EDGES_FILE" --out "$RENDER_DIR" --sources-only \
              --fold-below "$FOLD_BELOW"
      }

      check_render() {
          if [ "$RENDER_CHECK" = "1" ]; then
              step 5 "compiling $RENDER_DIR with toolchain ${TOOLCHAIN:-default}"
              (cd "$RENDER_DIR" && cargo "${TOOLCHAIN_ARG[@]}" check "${CHECK_ARGS[@]}")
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
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render-resident.sh
    mode: replace
    content: |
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
      export RUSTIR_TOOLCHAIN="${RUSTIR_TOOLCHAIN:-nightly-2026-11-25}"
      export RENDER_DIR="${RENDER_DIR:-$RUSTIR_DIR/testrag}"
      export RUSTIR_FOLD_BELOW="${RUSTIR_FOLD_BELOW:-200}"

      exec "$SCRIPT_DIR/render.sh" "$@"
  reason: "Restore cargo-args, check-args and rustflags defaults in render.sh and remove them from render-resident.sh"
```
/answer d713-b5-0 allow
Result Stats: id=c8d328ff-aa33-4e2d-b7a6-001b50a35fdb, total: 34232, in: 10, out: 13551, reason: 0, read: 38291, write: 20671, start: 1796118489952, end: 1796118493568, time: 3570, total: 69670, io: 0, control: 46, sent: 0, recv: 84
Die drei Defaults stehen jetzt wieder in `render.sh`. Ich habe nichts ausgeführt und nichts getestet.

- **`render.sh`:**
  - `DEFAULT_CARGO_ARGS="--lib --profile test"`
  - `DEFAULT_CHECK_ARGS="--lib --profile test"`
  - `DEFAULT_RUSTFLAGS="-A non_snake_case -A non_upper_case_globals"`
  - Diese Werte stehen wieder im Hilfetext und werden von `RUSTIR_CARGO_ARGS`, `RENDER_CHECK_ARGS` und `RUSTIR_RUSTFLAGS` überschrieben.
- **`render-resident.sh`:** Es setzt nur noch `SOURCE_DIR`, `RUSTIR_PACKAGE`, `RUSTIR_PREFIX`, `RUSTIR_TOOLCHAIN`, `RENDER_DIR` und `RUSTIR_FOLD_BELOW=200`.

`--fold-below` steht in `render.sh` weiter auf `0`. Der Wert 200 gilt damit nur über `render-resident.sh`. Wenn du ihn auch als generischen Default willst, verschiebe ich ihn zurück.
Ja fold below und die ToolChain sind auch defaults
export RUSTIR_TOOLCHAIN="${RUSTIR_TOOLCHAIN:-nightly-2026-11-25}"
SystemInit:  id=c8d328ff-aa33-4e2d-b7a6-001b50a35fdb, cwd=/home/user/xyan/xy.ai.workbench/ast-engines/rustir, model=claude-sonnet-5-5
ReasoningToken: 131
Control Request:
```yaml
id: d713-b6-0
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
      Usage: $(basename "$0") --source-dir DIR --package NAME --prefix NAME --render-dir DIR [options]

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
        --prefix NAME         Object name prefix the driver records edges for.
                              [env: RUSTIR_PREFIX]
        --render-dir DIR      Crate directory the sources are rendered into.
                              [env: RENDER_DIR]

      Optional options:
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
          [ -n "$PREFIX" ] || die "--prefix is required (see --help)"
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
          (
              # cargo locates the enclosing workspace from any directory below it
              cd "$SOURCE_DIR"
              export CARGO_TARGET_DIR="$OUT_DIR/workspace-target"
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
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render-resident.sh
    mode: replace
    content: |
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
  reason: Move toolchain and fold-below defaults back into render.sh; reduce render-resident.sh to the four project-specific values
```
/answer d713-b6-0 allow
Result Stats: id=c8d328ff-aa33-4e2d-b7a6-001b50a35fdb, total: 46254, in: 14, out: 19435, reason: 0, read: 80181, write: 26805, start: 1796118567033, end: 1796118570649, time: 3567, total: 97992, io: 0, control: 49, sent: 0, recv: 83
`render.sh` hat jetzt wieder `DEFAULT_TOOLCHAIN="nightly-2026-11-25"` und `DEFAULT_FOLD_BELOW="200"`. Getestet oder ausgeführt habe ich nichts.

- **Toolchain:** Der Default steht auch wieder im Hilfetext. Die Sonderbehandlung für eine leere Toolchain ist weg, weil sie jetzt nie leer ist. Aufgerufen wird wieder `cargo "+$TOOLCHAIN"`.
- **`render-resident.sh`:** Es setzt nur noch die vier projektspezifischen Werte:
  - `SOURCE_DIR` (`rag/resident/src/resident`)
  - `RUSTIR_PACKAGE` (`xy-ai-resident`)
  - `RUSTIR_PREFIX` (`resident`)
  - `RENDER_DIR` (`rustir/testrag`)
- **Pflichtoptionen:** `--source-dir`, `--package`, `--prefix` und `--render-dir` sind in `render.sh` weiterhin Pflicht. Du kannst `render.sh` also nur mit diesen vier Angaben aufrufen.
