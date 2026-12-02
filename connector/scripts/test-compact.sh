#!/usr/bin/env bash
# Compact wrapper around the JUnit Platform Console Launcher (token-saving for agents).
#
# Compiles the tests below test/ (mirroring the package structure of src/, integration
# tests may sit in the root package) together with the production code from src/ and
# runs them. Only the sources reachable from the tests are compiled (javac -sourcepath),
# so nothing depends on the Eclipse build output (.bin). Library jars are taken from
# the "lib" entries of the Eclipse .classpath.
#
# Success: one line with the number of passed tests (+ warning hint if any)
# Failure: summary (errors, failed tests, warnings) + path to the full dump
#
# Usage: scripts/test-compact.sh [console-launcher-args...]
#        e.g. `--select-class xy.ai.conscious.core.ConfigManagerTest`
#             `--select-method xy.ai.conscious.core.ConfigManagerTest#setKey_notifiesOnlyOnChange`
#             `--select-package xy.ai.conscious.core`
#        Without arguments all tests found below test/ are executed.
# Env:   MAX_LINES (default 15)  max. lines per summary section
#        DUMP_DIR  (default ${TMPDIR:-/tmp})
#        JAVA_HOME (optional)    JDK to use instead of the one on the PATH

set -u
MAX_LINES="${MAX_LINES:-15}"
DUMP_DIR="${DUMP_DIR:-${TMPDIR:-/tmp}}"

cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 2

JUNIT_JAR="../tools/junit-platform-console-standalone-6.1.3.jar"
SRC_DIR="src"
TEST_DIR="test"

JAVA=java
JAVAC=javac
if [ -n "${JAVA_HOME:-}" ]; then
  JAVA="$JAVA_HOME/bin/java"
  JAVAC="$JAVA_HOME/bin/javac"
fi

if [ ! -f "$JUNIT_JAR" ]; then
  echo "FAIL: JUnit console launcher not found: $(pwd)/$JUNIT_JAR"
  exit 2
fi
if ! command -v "$JAVAC" >/dev/null 2>&1 || ! command -v "$JAVA" >/dev/null 2>&1; then
  echo "FAIL: java/javac not found (set JAVA_HOME or PATH)"
  exit 2
fi

work="$(mktemp -d "$DUMP_DIR/junit-test-XXXXXX")" || exit 2
trap 'rm -rf "$work"' EXIT
classes="$work/classes"
mkdir -p "$classes"
c_out="$work/compile.txt"
t_out="$work/stdout.txt"
t_err="$work/stderr.txt"
: >"$c_out"; : >"$t_out"; : >"$t_err"

# ---- Libraries from the Eclipse .classpath (paths are relative to this project) ----
libs=""
missing=""
if [ -f .classpath ]; then
  while IFS= read -r p; do
    [ -z "$p" ] && continue
    if [ -f "$p" ]; then libs="${libs:+$libs:}$p"; else missing+="${missing:+$'\n'}$p"; fi
  done < <(sed -n 's/.*kind="lib"[^>]*path="\([^"]*\)".*/\1/p' .classpath)
fi

# ---- Test sources ----
mapfile -t test_sources < <(find "$TEST_DIR" -name '*.java' 2>/dev/null | sort)
if [ "${#test_sources[@]}" -eq 0 ]; then
  echo "FAIL: no test sources found below $(pwd)/$TEST_DIR"
  exit 2
fi

# Compiler diagnostics as "E|msg @ file:line" / "W|msg @ file:line" (deduplicated).
# Warnings of production code are ignored, only warnings of the tests are reported.
diag() {
  awk -v tdir="$TEST_DIR/" '
    match($0, /^[^ ]+\.java:[0-9]+: (error|warning): /) {
      head = substr($0, 1, RLENGTH); rest = substr($0, RLENGTH + 1)
      loc = head; sub(/: (error|warning): $/, "", loc)
      if (head ~ /: error: $/) print "E|" rest " @ " loc
      else if (index(loc, tdir) == 1) print "W|" rest " @ " loc
      next
    }
    /^error: / { print "E|" substr($0, 8) }
  ' "$c_out" | awk '!seen[$0]++'
}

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

section() { # $1=title  $2=content
  [ -z "$2" ] && return
  local total; total=$(grep -c '' <<<"$2")
  echo "$1"
  head -n "$MAX_LINES" <<<"$2" | sed 's/^/  /'
  [ "$total" -gt "$MAX_LINES" ] && echo "  ... +$((total - MAX_LINES)) more"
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

# ---- 1. Compile tests + referenced production code ----
"$JAVAC" -encoding UTF-8 -proc:none -Xlint:-options -implicit:class \
  -d "$classes" -cp "$JUNIT_JAR${libs:+:$libs}" -sourcepath "$SRC_DIR" \
  "${test_sources[@]}" >"$c_out" 2>&1
c_rc=$?

diag_all="$(diag)"
n_err=$(grep -c '^E|' <<<"$diag_all")
n_warn=$(grep -c '^W|' <<<"$diag_all")
[ -n "$missing" ] && n_warn=$((n_warn + $(grep -c '' <<<"$missing")))

if [ "$c_rc" -ne 0 ]; then
  rc="$c_rc"
  write_dump
  echo "FAIL (exit $rc): build failed - $n_err errors, $n_warn warnings"
  section "Errors:" "$(grep '^E|' <<<"$diag_all" | cut -c3-)"
  section "Missing libraries:" "$missing"
  section "Warnings:" "$(grep '^W|' <<<"$diag_all" | cut -c3-)"
  if [ "$n_err" -eq 0 ]; then
    echo "Unrecognized compiler failure, last lines:"
    tail -n 15 "$c_out" | sed 's/^/  /'
  fi
  echo "Full details: $dump"
  exit "$rc"
fi

# ---- 2. Run tests ----
if [ "$#" -eq 0 ]; then
  # JUnit default (Test*, *Test, *Tests) plus integration tests named *IT
  selectors=(--scan-classpath "$classes" --include-classname '^(.+[.$])?(Test.*|.*Tests?|.*IT)$')
else
  selectors=("$@")
fi
"$JAVA" -jar "$JUNIT_JAR" execute \
  --disable-banner --disable-ansi-colors --details=tree --fail-if-no-tests \
  -cp "$classes:$SRC_DIR:$TEST_DIR${libs:+:$libs}" \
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
echo "Full details: $dump"
exit "$rc"
