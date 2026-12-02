#!/usr/bin/env bash
# Runs the JUnit tests of the Eclipse plugin - token-saving for agents.
#
# Depends on the build: scripts/build-compact.sh runs first (a no-op if nothing changed).
# The tests below test/ (mirroring the package structure of src/) are then compiled
# against .bin and executed with the JUnit Platform Console Launcher.
#
# Detail levels:
#   compact (default)  Success: one line with the number of passed tests (+ warning hint)
#                      Failure: summary (errors, failed tests, warnings) + path to the full dump
#   verbose (-v)       additionally prints the complete build output, compiler output
#                      and the full test tree of the console launcher
#
# Usage: scripts/test-compact.sh [-v|--verbose] [-c|--clean] [console-launcher-args...]
#        -c  force a full rebuild before running the tests
#        e.g. `--select-class xy.ai.workbench.eclipse.ConfigManagerAdapterTest`
#             `--select-method xy.ai.workbench.eclipse.ConfigManagerAdapterTest#someTest`
#             `--select-package xy.ai.workbench.eclipse`
#        Without launcher arguments all tests found below test/ are executed.
# Env:   see scripts/common.sh (ECLIPSE_INSTALL_DIR, JAVA_HOME, BUILD_DIR, TEST_DIRS,
#        MAX_LINES, DUMP_DIR, ...)
# Exit:  0 ok, 1 build/test failure, 2 setup problem

set -u
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=common.sh
. "$SCRIPT_DIR/common.sh"

VERBOSE="${VERBOSE:-0}"
CLEAN=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    -v|--verbose) VERBOSE=1; shift ;;
    -c|--clean) CLEAN=1; shift ;;
    -h|--help) sed -n '2,/^$/p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
    --) shift; break ;;
    *) break ;;
  esac
done

setup_toolchain

if [ ! -f "$JUNIT_JAR" ]; then
  echo "FAIL: JUnit console launcher not found: $JUNIT_JAR"
  exit 2
fi

# ---- 0. Build (prerequisite) ----
build_args=()
[ "$VERBOSE" -eq 1 ] && build_args+=(-v)
[ "$CLEAN" -eq 1 ] && build_args+=(-c)
build_out="$("$SCRIPT_DIR/build-compact.sh" "${build_args[@]}" 2>&1)"
build_rc=$?
if [ "$build_rc" -ne 0 ] || [ "$VERBOSE" -eq 1 ] || grep -q 'warning' <<<"$build_out"; then
  echo "$build_out"
fi
if [ "$build_rc" -ne 0 ]; then
  exit "$build_rc"
fi
build_classes="$BUILD_DIR"

setup_classpath

mapfile -t test_sources < <(find "${TEST_LIST[@]}" -name '*.java' 2>/dev/null | sort)
if [ "${#test_sources[@]}" -eq 0 ]; then
  echo "FAIL: no test sources found in ${TEST_DIRS:-test} below $ROOT"
  exit 2
fi

mkdir -p "$DUMP_DIR"
work="$(mktemp -d "$DUMP_DIR/junit-test-XXXXXX")" || exit 2
trap 'rm -rf "$work"' EXIT
test_classes="$work/test-classes"
mkdir -p "$test_classes"
c_out="$work/compile.txt"
t_out="$work/stdout.txt"
t_err="$work/stderr.txt"
: >"$c_out"; : >"$t_out"; : >"$t_err"

# JUnit first: Eclipse ships its own (older) JUnit bundles which must not shadow the launcher.
test_dirs_cp="$(printf '%s:' "${TEST_LIST[@]/#/$ROOT/}")"
run_cp="$JUNIT_JAR:$test_classes:${test_dirs_cp}$build_classes:$compile_cp"

# Failed tests from the "Failures (n):" section of the console launcher summary,
# as "Class:method() => message @ File.java:line"
failed_tests() {
  awk '
    function flush() { if (name != "") print name " => " msg (src != "" ? " @ " src : ""); name = "" }
    /^Failures \([0-9]+\):/ { infail = 1; next }
    !infail { next }
    /^[A-Za-z]/ { flush(); infail = 0; next }
    /^  [^ ]/ {
      flush(); name = $0; sub(/^ +/, "", name); sub(/^JUnit Jupiter:/, "", name)
      msg = ""; src = ""; next
    }
    /^ +=> / { if (msg == "") { msg = $0; sub(/^ *=> /, "", msg) } next }
    src == "" && /\([A-Za-z0-9_$]+\.java:[0-9]+\)/ && $0 !~ /org\.junit|org\.opentest4j|java\.base|jdk\.internal|java\.util/ {
      if (match($0, /\([A-Za-z0-9_$]+\.java:[0-9]+\)/)) src = substr($0, RSTART + 1, RLENGTH - 2)
    }
    END { flush() }
  ' "$t_out" | awk '!seen[$0]++'
}

write_dump() {
  dump="$DUMP_DIR/junit-test-dump-$(date +%Y%m%d-%H%M%S).log"
  {
    echo "### COMPILE EXIT CODE: ${c_rc:-n/a}"
    echo "### TEST EXIT CODE: ${rc:-n/a}"
    [ -n "$missing" ] && { echo "### MISSING LIBRARIES (from .classpath)"; echo "$missing"; }
    echo "### COMPILER OUTPUT"; cat "$c_out"
    echo; echo "### STDERR"; cat "$t_err"
    echo; echo "### STDOUT"; cat "$t_out"
  } >"$dump"
}

verbose_output() {
  [ "$VERBOSE" -eq 1 ] || return 0
  echo "--- compiler output ---"; cat "$c_out"
  echo "--- test stdout ---"; cat "$t_out"
  echo "--- test stderr ---"; cat "$t_err"
  echo "--- end ---"
}

# ---- 1. Compile tests against the build output ----
write_javac_args "$work/javac.args" "$JUNIT_JAR:$build_classes:$compile_cp" "$test_classes" "${test_sources[@]}"
"$JAVAC" "@$work/javac.args" >"$c_out" 2>&1
c_rc=$?

diag_all="$(diag "$c_out")"
n_err=$(grep -c '^E|' <<<"$diag_all")
n_warn=$(grep -c '^W|' <<<"$diag_all")
[ -n "$missing" ] && n_warn=$((n_warn + $(grep -c '' <<<"$missing")))

if [ "$c_rc" -ne 0 ]; then
  rc=1
  write_dump
  echo "FAIL (exit $rc): test compilation failed - $n_err errors, $n_warn warnings"
  section "Errors:" "$(grep '^E|' <<<"$diag_all" | cut -c3-)"
  section "Missing libraries:" "$missing"
  section "Warnings:" "$(grep '^W|' <<<"$diag_all" | cut -c3-)"
  if [ "$n_err" -eq 0 ]; then
    echo "Unrecognized compiler failure, last lines:"
    tail -n 15 "$c_out" | sed 's/^/  /'
  fi
  verbose_output
  echo "Full details: $dump"
  exit "$rc"
fi

# ---- 2. Run tests (classpath via argument file, the Eclipse plugin list is very long) ----
if [ "$#" -eq 0 ]; then
  # JUnit default (Test*, *Test, *Tests) plus integration tests named *IT
  selectors=(--scan-classpath "$test_classes" --include-classname '^(.+[.$])?(Test.*|.*Tests?|.*IT)$')
else
  selectors=("$@")
fi
printf -- '-cp "%s"\n' "$run_cp" >"$work/java.args"
"$JAVA" "@$work/java.args" org.junit.platform.console.ConsoleLauncher execute \
  --disable-banner --disable-ansi-colors --details=tree --fail-if-no-tests \
  "${selectors[@]}" >"$t_out" 2>"$t_err"
rc=$?

# Counters from the console launcher summary, e.g. "[        12 tests successful      ]"
count() { awk -v what="$1" '$0 ~ ("^\\[ +[0-9]+ tests " what) { print $2; f = 1; exit } END { if (!f) print 0 }' "$t_out"; }
passed=$(count successful)
failed=$(count failed)
ignored=$(count skipped)

if [ "$rc" -eq 0 ]; then
  msg="OK: $passed tests passed"
  [ "$ignored" -gt 0 ] && msg+=", $ignored ignored"
  if [ "$n_warn" -gt 0 ]; then
    write_dump
    msg+=" ($n_warn warnings, details: $dump)"
  fi
  echo "$msg"
  verbose_output
  exit 0
fi

# ---- Failure ----
write_dump
ft="$(failed_tests)"
if [ "$passed" -eq 0 ] && [ "$failed" -eq 0 ]; then
  echo "FAIL (exit $rc): no tests executed - $n_err errors, $n_warn warnings"
else
  echo "FAIL (exit $rc): $failed failed, $passed passed - $n_err errors, $n_warn warnings"
fi
section "Failed tests:" "$ft"
section "Warnings:" "$(grep '^W|' <<<"$diag_all" | cut -c3-)"

# Fallback: nothing structured recognized -> show last stderr/stdout lines
if [ -z "$ft" ]; then
  echo "Unrecognized failure, last output lines:"
  { cat "$t_err"; cat "$t_out"; } | tail -n 15 | sed 's/^/  /'
fi
verbose_output
echo "Full details: $dump"
exit "$rc"
