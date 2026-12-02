#!/usr/bin/env bash
# Builds the Eclipse plugin classes with plain javac (no Maven) - token-saving for agents.
#
# Compiles all sources of the .classpath source folders (src, connector/src) against the
# Eclipse plugin jars + the libraries of .classpath into .bin (non-java resources
# are copied along). The result is NOT the productive plugin, it only serves compile
# checks and tests. The build is skipped if sources and classpath are unchanged.
#
# Detail levels:
#   compact (default)  one line: OK / FAIL + short sections (errors, warnings)
#                      and, if needed, the path to the full dump
#   verbose (-v)       additionally prints setup info and the complete compiler output
#
# Usage: scripts/build-compact.sh [-v|--verbose] [-c|--clean]
#        -c  force a full rebuild even if nothing changed
# Env:   see scripts/common.sh (ECLIPSE_INSTALL_DIR, JAVA_HOME, BUILD_DIR, MAX_LINES, ...)
# Exit:  0 ok, 1 compile errors, 2 setup problem

set -u
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=common.sh
. "$SCRIPT_DIR/common.sh"

VERBOSE="${VERBOSE:-0}"
CLEAN=0
for arg in "$@"; do
  case "$arg" in
    -v|--verbose) VERBOSE=1 ;;
    -c|--clean) CLEAN=1 ;;
    -h|--help) sed -n '2,/^$/p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "FAIL: unknown option '$arg' (see --help)"; exit 2 ;;
  esac
done

setup_toolchain
setup_classpath

if [ "${#SRC_LIST[@]}" -eq 0 ]; then
  echo "FAIL: no source directories found (${SRC_DIRS:-src connector/src}) below $ROOT"
  exit 2
fi
mapfile -t sources < <(find "${SRC_LIST[@]}" -name '*.java' | sort)
if [ "${#sources[@]}" -eq 0 ]; then
  echo "FAIL: no java sources found in ${SRC_LIST[*]}"
  exit 2
fi

classes="$BUILD_DIR"
sigfile="$BUILD_DIR/.build-signature"
sig="$({
  find "${SRC_LIST[@]}" -type f -printf '%p %T@ %s\n' | sort
  echo "$compile_cp"
  echo "$JAVAC ${JAVA_RELEASE:-}"
} | md5sum | cut -d' ' -f1)"

if [ "$CLEAN" -eq 0 ] && [ -d "$classes" ] && [ -f "$sigfile" ] && [ "$(cat "$sigfile")" = "$sig" ]; then
  echo "OK: build up to date ($classes)"
  exit 0
fi

mkdir -p "$DUMP_DIR"
work="$(mktemp -d "$DUMP_DIR/build-XXXXXX")" || exit 2
trap 'rm -rf "$work"' EXIT
c_out="$work/compile.txt"
: >"$c_out"

rm -rf "$classes" "$sigfile"
mkdir -p "$classes"

# ---- 1. Compile (classpath via argument file: far too long for the command line) ----
write_javac_args "$work/javac.args" "$compile_cp" "$classes" "${sources[@]}"
"$JAVAC" "@$work/javac.args" >"$c_out" 2>&1
c_rc=$?

# ---- 2. Resources ----
if [ "$c_rc" -eq 0 ]; then
  for d in "${SRC_LIST[@]}"; do
    (cd "$d" && find . -type f ! -name '*.java' -print0 | xargs -0 -r cp --parents -t "$classes")
  done
fi

diag_all="$(diag "$c_out")"
n_err=$(grep -c '^E|' <<<"$diag_all")
n_warn=$(grep -c '^W|' <<<"$diag_all")
[ -n "$missing" ] && n_warn=$((n_warn + $(grep -c '' <<<"$missing")))

write_dump() {
  dump="$DUMP_DIR/build-dump-$(date +%Y%m%d-%H%M%S).log"
  {
    echo "### COMPILE EXIT CODE: $c_rc"
    echo "### JAVAC: $JAVAC ($("$JAVAC" -version 2>&1))"
    echo "### SOURCES: ${#sources[@]} files in ${SRC_LIST[*]}"
    [ -n "$missing" ] && { echo "### MISSING LIBRARIES (from .classpath)"; echo "$missing"; }
    echo "### CLASSPATH"; tr ':' '\n' <<<"$compile_cp"
    echo; echo "### COMPILER OUTPUT"; cat "$c_out"
  } >"$dump"
}

verbose_info() {
  [ "$VERBOSE" -eq 1 ] || return 0
  echo "Sources:   ${#sources[@]} files in ${SRC_LIST[*]}"
  echo "Classpath: $(tr ':' '\n' <<<"$lib_cp" | grep -c .) libs + $(tr ':' '\n' <<<"$eclipse_cp" | grep -c .) Eclipse plugin jars"
  echo "Compiler:  $JAVAC ($("$JAVAC" -version 2>&1))"
  echo "Output:    $classes"
  echo "--- compiler output ---"
  cat "$c_out"
  echo "--- end ---"
}

if [ "$c_rc" -ne 0 ]; then
  write_dump
  echo "FAIL (exit $c_rc): build failed - $n_err errors, $n_warn warnings"
  section "Errors:" "$(grep '^E|' <<<"$diag_all" | cut -c3-)"
  section "Missing libraries:" "$missing"
  section "Warnings:" "$(grep '^W|' <<<"$diag_all" | cut -c3-)"
  if [ "$n_err" -eq 0 ]; then
    echo "Unrecognized compiler failure, last lines:"
    tail -n 15 "$c_out" | sed 's/^/  /'
  fi
  verbose_info
  echo "Full details: $dump"
  exit 1
fi

echo "$sig" >"$sigfile"
n_classes=$(find "$classes" -name '*.class' | grep -c .)
msg="OK: build successful ($n_classes classes in $classes)"
if [ "$n_warn" -gt 0 ]; then
  write_dump
  msg+=" ($n_warn warnings, details: $dump)"
fi
echo "$msg"
if [ "$VERBOSE" -eq 1 ]; then
  section "Missing libraries:" "$missing"
  verbose_info
fi
exit 0
