# shellcheck shell=bash
# Shared helpers of build-compact.sh and test-compact.sh (sourced, never executed directly).
#
# Env (all optional):
#   ECLIPSE_INSTALL_DIR  Eclipse installation providing the plugin jars (compile classpath)
#   JAVA_HOME            JDK to use instead of the one on the PATH
#   JAVA_RELEASE         passed to javac as --release (default: none = JDK default)
#   BUILD_DIR            output directory, emptied on every rebuild (default: <project>/.bin)
#   SRC_DIRS             space separated production source dirs (default: "src connector/src", see .classpath)
#   TEST_DIRS            space separated test source dirs (default: "test")
#   JUNIT_JAR            JUnit console launcher (default: tools/junit-platform-console-standalone-6.1.3.jar)
#   MAX_LINES            max. lines per summary section (default 15)
#   DUMP_DIR             where detail dumps are written (default: ${TMPDIR:-/tmp})

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2

MAX_LINES="${MAX_LINES:-15}"
DUMP_DIR="${DUMP_DIR:-${TMPDIR:-/tmp}}"
BUILD_DIR="${BUILD_DIR:-$ROOT/.bin}"
ECLIPSE_INSTALL_DIR="${ECLIPSE_INSTALL_DIR:-/home/user/Downloads/eclipse-committers-2025-06-R-linux-gtk-x86_64/eclipse}"
JUNIT_JAR="${JUNIT_JAR:-$ROOT/tools/junit-platform-console-standalone-6.1.3.jar}"

existing_dirs() { local d; for d in "$@"; do [ -d "$d" ] && echo "$d"; done; }
read -ra _src_dirs <<<"${SRC_DIRS:-src connector/src}"
read -ra _test_dirs <<<"${TEST_DIRS:-test}"
mapfile -t SRC_LIST < <(existing_dirs "${_src_dirs[@]}")
mapfile -t TEST_LIST < <(existing_dirs "${_test_dirs[@]}")

# Sets JAVA / JAVAC (JAVA_HOME wins over PATH).
setup_toolchain() {
  JAVA=java
  JAVAC=javac
  if [ -n "${JAVA_HOME:-}" ]; then
    JAVA="$JAVA_HOME/bin/java"
    JAVAC="$JAVA_HOME/bin/javac"
  fi
  if ! command -v "$JAVAC" >/dev/null 2>&1 || ! command -v "$JAVA" >/dev/null 2>&1; then
    echo "FAIL: java/javac not found (set JAVA_HOME or PATH)"
    exit 2
  fi
}

# Sets:
#   lib_cp      libraries of the "lib" entries of .classpath (absolute paths)
#   eclipse_cp  all plugin jars of the Eclipse installation
#   missing     lib entries of .classpath whose file does not exist (newline separated)
#   compile_cp  lib_cp:eclipse_cp (libs first, like the bundle's own Bundle-ClassPath)
setup_classpath() {
  local plugins="$ECLIPSE_INSTALL_DIR/plugins" p
  if [ ! -d "$plugins" ]; then
    echo "FAIL: Eclipse plugins directory not found: $plugins (set ECLIPSE_INSTALL_DIR)"
    exit 2
  fi
  eclipse_cp="$(find "$plugins" -maxdepth 1 -name '*.jar' | sort | paste -sd:)"
  if [ -z "$eclipse_cp" ]; then
    echo "FAIL: no jars found in $plugins"
    exit 2
  fi
  lib_cp=""
  missing=""
  if [ -f .classpath ]; then
    while IFS= read -r p; do
      [ -z "$p" ] && continue
      if [ -f "$ROOT/$p" ]; then lib_cp="${lib_cp:+$lib_cp:}$ROOT/$p"; else missing+="${missing:+$'\n'}$p"; fi
    done < <(sed -n 's/.*kind="lib"[^>]*path="\([^"]*\)".*/\1/p' .classpath)
  fi
  compile_cp="${lib_cp:+$lib_cp:}$eclipse_cp"
}

# Compiler diagnostics as "E|msg @ file:line" / "W|msg @ file:line" (deduplicated).
# $1 = file with the javac output
diag() {
  awk '
    match($0, /^[^ ]+\.java:[0-9]+: (error|warning): /) {
      head = substr($0, 1, RLENGTH); rest = substr($0, RLENGTH + 1)
      loc = head; sub(/: (error|warning): $/, "", loc)
      if (head ~ /: error: $/) print "E|" rest " @ " loc
      else print "W|" rest " @ " loc
      next
    }
    /^error: / { print "E|" substr($0, 8) }
  ' "$1" | awk '!seen[$0]++'
}

# $1=title  $2=content (limited to MAX_LINES)
section() {
  [ -z "$2" ] && return
  local total; total=$(grep -c '' <<<"$2")
  echo "$1"
  head -n "$MAX_LINES" <<<"$2" | sed 's/^/  /'
  [ "$total" -gt "$MAX_LINES" ] && echo "  ... +$((total - MAX_LINES)) more"
}

# Writes a javac argument file: classpath, extra options and one source per line.
# $1=argfile  $2=classpath  $3=output dir  then the sources
write_javac_args() {
  local argfile="$1" cp="$2" out="$3"; shift 3
  {
    printf -- '-cp "%s"\n' "$cp"
    printf -- '-d "%s"\n' "$out"
    printf -- '-encoding UTF-8\n-proc:none\n-Xlint:-options\n'
    [ -n "${JAVA_RELEASE:-}" ] && printf -- '--release %s\n' "$JAVA_RELEASE"
    printf '"%s"\n' "$@"
  } >"$argfile"
}
