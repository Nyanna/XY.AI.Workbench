Ich benötige für das Eclipe Plugin `/home/user/xyan/xy.ai.workbench` ein Setup mit dem ein Build durchgeführt und ein Testlauf mit JUnit gestartet werden kann.

Das bisherige Skript `/home/user/xyan/xy.ai.workbench/build.sh` dient als Vorlage und soll ersetzt werden 

- Build und Testlauf sollen getrennt Aufrufbar sein. Der Testlauf hängt jedoch vom Build ab.
- Build und Testlauf sollen einen zweistufigen Detailgrad haben analog zu `/home/user/xyan/xy.ai.workbench/connector/scripts/test-compact.sh`
- Hinweis: Der Build über Maven wird nicht für die Erstellung des produktiven Plugins verwendet
- Es wurdebereits ein Test in `/home/user/xyan/xy.ai.workbench/rag/resident/tests` angelegt
SystemInit:  id=e7d3d32c-d5a1-422c-9c03-463503bc38dd, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Ich sehe mir zuerst das Projekt, das alte Skript und die Vorlage an.
ReasoningToken: 14
Control Request:
```yaml
id: ff50-142-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - cat build.sh
    - echo ------
    - cat connector/scripts/test-compact.sh
    - echo ------
    - ls -la . connector/scripts
    - echo ----; find rag/resident -not -path '*/.git/*' | head -80
  reason: "build.sh, test-compact.sh und Projektstruktur ansehen"
```
/answer ff50-142-0 allow
Control Request:
```yaml
id: ff50-143-142
result:
  structuredContent:
    results:
    - index: 0
      stdout_file: /tmp/mcpc-stdout-jf5rc0nb.log
      stdout_file_stats:
        path: /tmp/mcpc-stdout-jf5rc0nb.log
        size_bytes: 16786
        lines: 400
        words: 1699
        complexity: 0.625
        created: 2026-12-02T13:02:36.573468+00:00
        modified: 2026-12-02T13:02:36.573468+00:00
        accessed: 2026-12-02T13:02:36.573468+00:00
        line_length_max: 126
        line_length_min: 0
        line_length_avg: 40.97
        words_per_line_avg: 4.25
        checksum: 98ab275ea180c1900fb782645230e5634a6b6da3dd1875b9070d23efc97a66e5
      warnings:
      - "STDOUT limit of characters exceeded, output saved to `/tmp/mcpc-stdout-jf5rc0nb.log`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, awk, ast_outline)."
```
/answer ff50-143-142 allow
Control Request:
```yaml
id: ff50-144-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - cat build.sh
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - cat connector/scripts/test-compact.sh
  reason: Ausgabe in Teilen lesen
```
/answer ff50-144-0 allow
Control Request:
```yaml
id: ff50-145-144
result:
  structuredContent:
    results:
    - index: 0
      stdout: "#!/usr/bin/env bash\n#\n# Builds XY.AI.Workbench\n# It also computes the compile classpath itself.\n#\n# Usage:\n#   ./build.sh                 -> mvn clean package\n#   ./build.sh clean verify    -> any other Maven goals/args are passed through\n#\nset -euo pipefail\n\nSCRIPT_DIR=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")\" && pwd)\"\nMAVEN_HOME=\"${SCRIPT_DIR}/tools/apache-maven-3.9.16\"\n\n# Override with: ECLIPSE_INSTALL_DIR=/path/to/eclipse ./build.sh\nECLIPSE_INSTALL_DIR=\"${ECLIPSE_INSTALL_DIR:-/home/user/Downloads/eclipse-committers-2025-06-R-linux-gtk-x86_64/eclipse}\"\nECLIPSE_PLUGINS_DIR=\"${ECLIPSE_INSTALL_DIR}/plugins\"\n\nif [ ! -d \"${ECLIPSE_PLUGINS_DIR}\" ]; then\n\techo \"ERROR: Eclipse plugins directory not found: ${ECLIPSE_PLUGINS_DIR}\" >&2\n\techo \"  Set ECLIPSE_INSTALL_DIR to point at your local Eclipse installation.\" >&2\n\texit 1\nfi\n\nLIBS_DIR=\"${SCRIPT_DIR}/libs\"\n\nif [ -z \"${JAVA_HOME:-}\" ]; then\n\tfor candidate in \\\n\t\t/usr/lib/jvm/java-21-openjdk-amd64 \\\n\t\t/usr/lib/jvm/java-1.21.0-openjdk-amd64 \\\n\t\t/usr/lib/jvm/default-java; do\n\t\tif [ -x \"${candidate}/bin/javac\" ]; then\n\t\t\tJAVA_HOME=\"${candidate}\"\n\t\t\tbreak\n\t\tfi\n\tdone\nfi\n\nif [ -z \"${JAVA_HOME:-}\" ] || [ ! -x \"${JAVA_HOME}/bin/javac\" ]; then\n\techo \"ERROR: no JDK 21 found. Set JAVA_HOME explicitly, e.g.:\" >&2\n\techo \"  JAVA_HOME=/usr/lib/jvm/java-21-openjdk-amd64 ./build.sh\" >&2\n\texit 1\nfi\n\nexport JAVA_HOME\nexport PATH=\"${JAVA_HOME}/bin:${MAVEN_HOME}/bin:${PATH}\"\n\n# Build an explicit, ':'-separated classpath\nshopt -s nullglob\nCP_ENTRIES=()\nfor jar in \"${ECLIPSE_PLUGINS_DIR}\"/*.jar \"${LIBS_DIR}\"/*.jar \"${LIBS_DIR}\"/*/*.jar; do\n\tCP_ENTRIES+=(\"${jar}\")\ndone\nshopt -u nullglob\n\nif [ \"${#CP_ENTRIES[@]}\" -eq 0 ]; then\n\techo \"ERROR: no jars found on classpath (checked ${ECLIPSE_PLUGINS_DIR} and ${LIBS_DIR})\" >&2\n\texit 1\nfi\n\nCOMPILE_CLASSPATH=\"$(IFS=:; echo \"${CP_ENTRIES[*]}\")\"\n\nGOALS=(\"$@\")\nif [ \"${#GOALS[@]}\" -eq 0 ]; then\n\tGOALS=(clean package)\nfi\n\n\"${MAVEN_HOME}/bin/mvn\" -q -ntp -B \\\n\t-Declipse.install.dir=\"${ECLIPSE_INSTALL_DIR}\" \\\n\t-Dcompile.classpath=\"${COMPILE_CLASSPATH}\" \\\n\t\"${GOALS[@]}\" && echo \"Successful\""
    - index: 1
      stdout_file: /tmp/mcpc-stdout-vakk2fe5.log
      stdout_file_stats:
        path: /tmp/mcpc-stdout-vakk2fe5.log
        size_bytes: 7252
        lines: 202
        words: 1034
        complexity: 0.62
        created: 2026-12-02T13:02:47.515337+00:00
        modified: 2026-12-02T13:02:47.515337+00:00
        accessed: 2026-12-02T13:02:47.515337+00:00
        line_length_max: 126
        line_length_min: 0
        line_length_avg: 34.9
        words_per_line_avg: 5.12
        checksum: d6b4a0e7a0d87efddccce6d087ba0963c9f5c4ef22bd575d79166c1aa5ff4ba6
      warnings:
      - "STDOUT limit of characters exceeded, output saved to `/tmp/mcpc-stdout-vakk2fe5.log`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, awk, ast_outline)."
```
/answer ff50-145-144 allow
Control Request:
```yaml
id: ff50-146-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "sed -n 1,110p connector/scripts/test-compact.sh"
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "sed -n 110,210p connector/scripts/test-compact.sh"
  reason: Vorlage test-compact.sh lesen
```
/answer ff50-146-0 allow
Control Request:
```yaml
id: ff50-147-146
result:
  structuredContent:
    results:
    - index: 0
      stdout_file: /tmp/mcpc-stdout-j9ouamod.log
      stdout_file_stats:
        path: /tmp/mcpc-stdout-j9ouamod.log
        size_bytes: 4165
        lines: 110
        words: 598
        complexity: 0.616
        created: 2026-12-02T13:02:59.588193+00:00
        modified: 2026-12-02T13:02:59.588193+00:00
        accessed: 2026-12-02T13:02:59.588193+00:00
        line_length_max: 126
        line_length_min: 0
        line_length_avg: 36.86
        words_per_line_avg: 5.44
        checksum: 47d5e196cab21461a86ba18a1240d63701f7a0f26dea4fda98250516b877ae91
      warnings:
      - "STDOUT limit of characters exceeded, output saved to `/tmp/mcpc-stdout-j9ouamod.log`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, awk, ast_outline)."
    - index: 1
      stdout_file: /tmp/mcpc-stdout-nbtq951k.log
      stdout_file_stats:
        path: /tmp/mcpc-stdout-nbtq951k.log
        size_bytes: 3111
        lines: 93
        words: 442
        complexity: 0.611
        created: 2026-12-02T13:02:59.588193+00:00
        modified: 2026-12-02T13:02:59.588193+00:00
        accessed: 2026-12-02T13:02:59.588193+00:00
        line_length_max: 124
        line_length_min: 0
        line_length_avg: 32.45
        words_per_line_avg: 4.75
        checksum: a3d7e46cc64ab5aee662a206e4118937a5014bebca1d018f0ca716bc704a478b
      warnings:
      - "STDOUT limit of characters exceeded, output saved to `/tmp/mcpc-stdout-nbtq951k.log`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, awk, ast_outline)."
```
/answer ff50-147-146 allow
Control Request:
```yaml
id: ff50-148-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - ls -la . connector/scripts libs tools 2>&1 | head -60
  reason: Projektstruktur
```
/answer ff50-148-0 allow
Control Request:
```yaml
id: ff50-149-148
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        .:
        total 204
        drwxrwxr-x 23 user user  4096 Dec  2 13:39 .
        drwxrwxr-x  6 user user  4096 Dec  1 11:35 ..
        drwxrwxr-x  7 user user  4096 Nov 26 19:37 ast-engines
        drwxrwxr-x  3 user user  4096 Dec  2 12:24 .bin
        -rw-rw-r--  1 user user   174 Nov 26 18:48 build.properties
        -rwxrwxr-x  1 user user  2074 Nov 26 18:48 build.sh
        -rw-rw-r--  1 user user  3344 Nov 26 18:48 .classpath
        drwxrwxr-x  3 user user  4096 Jul  5 18:28 .claude
        drwxrwxr-x 15 user user  4096 Nov 30 22:11 claude-code
        drwxrwxr-x  5 user user  4096 Nov 26 18:48 codegen
        -rw-rw-r--  1 user user    83 Dec  2 13:28 commands.json
        drwxrwxr-x  9 user user  4096 Dec  2 13:26 connector
        -rw-rw-r--  1 user user   568 Nov 26 18:48 contexts.xml
        -rw-rw-r--  1 user user    35 Nov 26 18:48 .diffignore
        drwxrwxr-x 10 user user  4096 Nov 26 18:48 docs
        drwxrwxr-x  8 user user  4096 Dec  2 13:51 .git
        -rw-rw-r--  1 user user   181 Nov 26 18:48 .gitignore
        drwxrwxr-x  2 user user  4096 Nov 26 18:48 icons
        drwxrwxr-x  2 user user  4096 Nov 26 18:48 language-tool
        drwxrwxr-x  5 user user  4096 Nov 26 18:48 libs
        drwxrwxr-x 11 user user  4096 Nov 27 12:44 mcpc
        -rw-rw-r--  1 user user    77 Nov 26 23:36 .mcpcignore
        drwxrwxr-x  2 user user  4096 Nov 26 18:48 META-INF
        -rw-rw-r--  1 user user 16937 Nov 30 23:13 plugin.xml
        -rw-rw-r--  1 user user  2813 Nov 26 18:48 pom.xml
        -rw-rw-r--  1 user user  1541 Dec  1 11:55 .project
        drwxrwxr-x  8 user user  4096 Dec  2 13:31 project
        drwxrwxr-x  2 user user  4096 Nov 26 18:48 proxy
        -rw-rw-r--  1 user user   318 Dec  1 11:40 .pydevproject
        drwxrwxr-x  5 user user  4096 Dec  1 08:51 rag
        -rw-rw-r--  1 user user 42939 Nov 26 18:48 README.md
        drwxrwxr-x  2 user user  4096 Nov 26 18:48 scripts
        drwxrwxr-x  2 user user  4096 Nov 26 18:48 .settings
        drwxrwxr-x  3 user user  4096 Aug 31  2025 src
        drwxrwxr-x  3 user user  4096 Dec  2 13:45 test
        -rw-rw-r--  1 user user  2949 Nov 30 23:21 TODO.md
        drwxrwxr-x  6 user user  4096 Dec  2 13:06 tools

        connector/scripts:
        total 16
        drwxrwxr-x 2 user user 4096 Dec  2 13:22 .
        drwxrwxr-x 9 user user 4096 Dec  2 13:26 ..
        -rwxrwxr-x 1 user user 7252 Dec  2 13:26 test-compact.sh

        libs:
        total 892
        drwxrwxr-x  5 user user   4096 Nov 26 18:48 .
        drwxrwxr-x 23 user user   4096 Dec  2 13:39 ..
        -rw-rw-r--  1 user user     34 Nov 26 18:48 allowed-artifacts.txt
        -rw-rw-r--  1 user user 252291 Nov  7 11:14 anthropic-connector.jar
        -rw-rw-r--  1 user user 211783 Sep 29 17:19 deepseek-connector.jar
        drwxrwxr-x  2 user user   4096 Nov 26 18:48 google
        -rw-rw-r--  1 user user  60087 Nov 26 18:48 jackson-dataformat-yaml-2.20.0.jar
        drwxrwxr-x  2 user user   4096 Nov 26 18:48 openai
        drwxrwxr-x  4 user user   4096 Nov 26 18:48 openapi
        -rw-rw-r--  1 user user   5622 Nov 26 18:48 pom.xml
        -rw-rw-r--  1 user user 339825 Nov 26 18:48 snakeyaml-2.4.jar
        -rwxrwxr-x  1 user user   6715 Nov 26 18:48 sync-classpath.py
```
/answer ff50-149-148 allow
Control Request:
```yaml
id: ff50-14a-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "sed -n 1,70p connector/scripts/test-compact.sh"
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "sed -n 71,140p connector/scripts/test-compact.sh"
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "sed -n 141,210p connector/scripts/test-compact.sh"
  reason: test-compact.sh in kleinen Teilen lesen
```
/answer ff50-14a-0 allow
ReasoningToken: 64
Control Request:
```yaml
id: ff50-14b-14a
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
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
    - index: 1
      stdout: |2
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
    - index: 2
      stdout: |2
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
```
/answer ff50-14b-14a allow
Control Request:
```yaml
id: ff50-14c-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - cat .classpath
  reason: "Struktur rag/resident, test, pom, build.properties, .classpath"
```
/answer ff50-14c-0 allow
Control Request:
```yaml
id: ff50-14d-14c
result:
  structuredContent:
    results:
    - index: 0
      stdout_file: /tmp/mcpc-stdout-_lb1b0fw.log
      stdout_file_stats:
        path: /tmp/mcpc-stdout-_lb1b0fw.log
        size_bytes: 3344
        lines: 43
        words: 148
        complexity: 0.541
        created: 2026-12-02T13:04:17.431261+00:00
        modified: 2026-12-02T13:04:17.431261+00:00
        accessed: 2026-12-02T13:04:17.431261+00:00
        line_length_max: 143
        line_length_min: 11
        line_length_avg: 76.77
        words_per_line_avg: 3.44
        checksum: cc1fb63ac5ef841e0390b187c6e244e5f2ec98be6399ba80581b3bffda2abbe7
      warnings:
      - "STDOUT limit of characters exceeded, output saved to `/tmp/mcpc-stdout-_lb1b0fw.log`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, awk, ast_outline)."
```
/answer ff50-14d-14c allow
ReasoningToken: 21
Control Request:
```yaml
id: ff50-14e-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - find rag/resident test -not -path '*/.git/*' | head -40; echo ---; cat build.properties; echo ---; cat .gitignore; echo ---; ls tools .bin
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - cat pom.xml
  reason: Verzeichnisse und Konfigurationsdateien einzeln lesen
```
/answer ff50-14e-0 deny Welche davon wird warum benötigt?
Result Stats: id=e7d3d32c-d5a1-422c-9c03-463503bc38dd, total: 21615, in: 12, out: 2708, reason: 291, read: 56365, write: 18895, start: 1796216687633, end: 1796216696430, time: 8748, total: 24185, io: 0, control: 49, sent: 0, recv: 171
ReasoningToken: 291
Ich habe in dem Aufruf mehrere Dinge zusammengefasst. Das brauche ich davon und das Folgende ist der Grund:

**Nötig**
- **`find rag/resident test`**: Ich muss wissen, wo der neue Test liegt und wie das Verzeichnis aufgebaut ist, also Quellordner, Package und Testklassen. Davon hängen Compile-Pfad und Testauswahl ab. Wenn `test/` und `rag/resident/tests` nebeneinander existieren, muss das Skript beide Wurzeln kennen.
- **`pom.xml`**: Das alte `build.sh` ruft Maven mit `-Dcompile.classpath` und `-Declipse.install.dir` auf. Ich muss wissen, was Maven außer dem Kompilieren noch tut (Ausgabeverzeichnis, Java-Release, Ressourcen). Nur so kann ich das im Ersatz nachbilden. Sie sagen, dass Maven nicht für das produktive Plugin gedacht ist. Ich muss daher prüfen, was der Build wirklich erzeugen soll.
- **`.classpath`**: Das ist ein Teil der Vorlage. `test-compact.sh` liest daraus die Bibliotheken. Ich muss prüfen, ob dort auch die Eclipse-Plugin-JARs und der Test-Ordner stehen.
- **`ls tools`**: Ich muss prüfen, ob `junit-platform-console-standalone-6.1.3.jar` dort liegt. Die Vorlage setzt es voraus.

**Verzichtbar**
- **`build.properties`, `.gitignore`, `ls .bin`**: Das ist nur Kontext. `.bin` ist vermutlich das Eclipse-Ausgabeverzeichnis. Ich bräuchte `.gitignore` nur, um Build-Ausgaben einzutragen. Das kann ich später gezielt prüfen.

Ich lese also zuerst nur `find` auf `rag/resident`, `pom.xml`, `.classpath` und `ls tools`. Soll ich so weitermachen?
rag/resident hat mit der Aufgabenstellung nichts zu tun; POM ist ok; kein Git verwenden; .classpath okay; ls tool ist nicht relevant. Die Referenzen funktioneiren, die jars liegen dort.
SystemInit:  id=e7d3d32c-d5a1-422c-9c03-463503bc38dd, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Verstanden. Ich lese nur `pom.xml` und `.classpath` und verwende kein Git.
ReasoningToken: 145
Control Request:
```yaml
id: ff50-14f-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - cat pom.xml
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - cat .classpath
  reason: "pom.xml und .classpath lesen, um Build-Parameter und Bibliotheken für das neue Setup zu übernehmen"
```
/answer ff50-14f-0 allow
Control Request:
```yaml
id: ff50-150-14f
result:
  structuredContent:
    results:
    - index: 0
      stdout: "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<project xmlns=\"http://maven.apache.org/POM/4.0.0\"\n\txmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"\n\txsi:schemaLocation=\"http://maven.apache.org/POM/4.0.0 http://maven.apache.org/xsd/maven-4.0.0.xsd\">\n\t<modelVersion>4.0.0</modelVersion>\n\n\t<groupId>xy.ai</groupId>\n\t<artifactId>xy.ai.workbench</artifactId>\n\t<version>260713.1.0</version>\n\t<packaging>jar</packaging>\n\n\t<name>XY.AI.Workbench</name>\n\n\t<properties>\n\t\t<project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>\n\t\t<maven.compiler.release>21</maven.compiler.release>\n\n\t\t<eclipse.install.dir>/home/user/Downloads/eclipse-committers-2025-06-R-linux-gtk-x86_64/eclipse</eclipse.install.dir>\n\t\t<eclipse.plugins.dir>${eclipse.install.dir}/plugins</eclipse.plugins.dir>\n\n\t\t<libs.dir>${project.basedir}/libs</libs.dir>\n\t\t<compile.classpath>${eclipse.plugins.dir}/*:${libs.dir}/*:${libs.dir}/openai/*:${libs.dir}/google/*</compile.classpath>\n\t</properties>\n\n\t<build>\n\t\t<directory>${project.basedir}/bin</directory>\n\t\t<outputDirectory>${project.basedir}/bin</outputDirectory>\n\t\t<sourceDirectory>src</sourceDirectory>\n\t\t<finalName>${project.artifactId}</finalName>\n\n\t\t<plugins>\n\t\t\t<plugin>\n\t\t\t\t<groupId>org.apache.maven.plugins</groupId>\n\t\t\t\t<artifactId>maven-compiler-plugin</artifactId>\n\t\t\t\t<version>3.13.0</version>\n\t\t\t\t<configuration>\n\t\t\t\t\t<fork>true</fork>\n\t\t\t\t\t<compilerArgs>\n\t\t\t\t\t\t<arg>-classpath</arg>\n\t\t\t\t\t\t<arg>${compile.classpath}</arg>\n\t\t\t\t\t</compilerArgs>\n\t\t\t\t</configuration>\n\t\t\t</plugin>\n\n\t\t\t<plugin>\n\t\t\t\t<groupId>org.apache.maven.plugins</groupId>\n\t\t\t\t<artifactId>maven-jar-plugin</artifactId>\n\t\t\t\t<version>3.4.1</version>\n\t\t\t\t<configuration>\n\t\t\t\t\t<archive>\n\t\t\t\t\t\t<manifestFile>META-INF/MANIFEST.MF</manifestFile>\n\t\t\t\t\t</archive>\n\t\t\t\t</configuration>\n\t\t\t</plugin>\n\n\t\t\t<plugin>\n\t\t\t\t<groupId>org.apache.maven.plugins</groupId>\n\t\t\t\t<artifactId>maven-resources-plugin</artifactId>\n\t\t\t\t<version>3.3.1</version>\n\t\t\t\t<executions>\n\t\t\t\t\t<execution>\n\t\t\t\t\t\t<id>assemble-plugin</id>\n\t\t\t\t\t\t<phase>package</phase>\n\t\t\t\t\t\t<goals>\n\t\t\t\t\t\t\t<goal>copy-resources</goal>\n\t\t\t\t\t\t</goals>\n\t\t\t\t\t\t<configuration>\n\t\t\t\t\t\t\t<outputDirectory>${project.build.directory}/${project.artifactId}</outputDirectory>\n\t\t\t\t\t\t\t<resources>\n\t\t\t\t\t\t\t\t<resource>\n\t\t\t\t\t\t\t\t\t<directory>${project.basedir}</directory>\n\t\t\t\t\t\t\t\t\t<includes>\n\t\t\t\t\t\t\t\t\t\t<include>META-INF/**</include>\n\t\t\t\t\t\t\t\t\t\t<include>plugin.xml</include>\n\t\t\t\t\t\t\t\t\t\t<include>icons/**</include>\n\t\t\t\t\t\t\t\t\t\t<include>libs/**</include>\n\t\t\t\t\t\t\t\t\t</includes>\n\t\t\t\t\t\t\t\t</resource>\n\t\t\t\t\t\t\t\t<!-- compiled classes go to the bundle root (\".\" in Bundle-ClassPath) -->\n\t\t\t\t\t\t\t\t<resource>\n\t\t\t\t\t\t\t\t\t<directory>${project.build.outputDirectory}</directory>\n\t\t\t\t\t\t\t\t</resource>\n\t\t\t\t\t\t\t</resources>\n\t\t\t\t\t\t</configuration>\n\t\t\t\t\t</execution>\n\t\t\t\t</executions>\n\t\t\t</plugin>\n\t\t</plugins>\n\t</build>\n</project>\n"
    - index: 1
      stdout_file: /tmp/mcpc-stdout-6ijcr1yj.log
      stdout_file_stats:
        path: /tmp/mcpc-stdout-6ijcr1yj.log
        size_bytes: 3344
        lines: 43
        words: 148
        complexity: 0.541
        created: 2026-12-02T13:06:40.714549+00:00
        modified: 2026-12-02T13:06:40.714549+00:00
        accessed: 2026-12-02T13:06:40.714549+00:00
        line_length_max: 143
        line_length_min: 11
        line_length_avg: 76.77
        words_per_line_avg: 3.44
        checksum: cc1fb63ac5ef841e0390b187c6e244e5f2ec98be6399ba80581b3bffda2abbe7
      warnings:
      - "STDOUT limit of characters exceeded, output saved to `/tmp/mcpc-stdout-6ijcr1yj.log`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, awk, ast_outline)."
```
/answer ff50-150-14f allow
Control Request:
```yaml
id: ff50-151-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "grep -o 'kind=\"[a-z]*\"[^>]*path=\"[^\"]*\"\\|path=\"[^\"]*\"[^>]*kind=\"[a-z]*\"' .classpath | cut -c1-140"
  reason: .classpath nur mit den relevanten Einträgen (kind/path) anzeigen
```
/answer ff50-151-0 allow
Control Request:
```yaml
id: ff50-152-151
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        kind="lib" path="libs/openai/openai-java-4.58.0.jar"
        kind="lib" path="libs/openai/openai-java-client-okhttp-4.58.0.jar"
        kind="lib" path="libs/openai/openai-java-core-4.58.0.jar"
        kind="lib" path="libs/google/guava-33.7.1-jre.jar"
        kind="lib" path="libs/google/api-common-2.68.0.jar"
        kind="lib" path="libs/google/error_prone_annotations-2.50.0.jar"
        kind="lib" path="libs/google/google-auth-library-credentials-1.52.0.jar"
        kind="lib" path="libs/google/google-auth-library-oauth2-http-1.52.0.jar"
        kind="lib" path="libs/google/google-genai-1.70.0.jar"
        kind="lib" path="libs/google/google-http-client-2.2.0.jar"
        kind="lib" path="libs/google/google-http-client-gson-2.2.0.jar"
        kind="lib" path="libs/google/gson-2.14.0.jar"
        kind="lib" path="libs/google/auto-value-annotations-1.11.0.jar"
        kind="lib" path="libs/openai/jackson-annotations-3.0-rc5.jar"
        kind="lib" path="libs/openai/jackson-core-2.20.0.jar"
        kind="lib" path="libs/openai/jackson-databind-2.20.0.jar"
        kind="lib" path="libs/openai/jackson-datatype-jdk8-2.22.2.jar"
        kind="lib" path="libs/openai/jackson-datatype-jsr310-2.22.2.jar"
        kind="lib" path="libs/openai/jackson-module-kotlin-2.22.2.jar"
        kind="lib" path="libs/openai/jackson-module-parameter-names-2.20.0.jar"
        kind="lib" path="libs/openai/kotlin-reflect-2.4.20.jar"
        kind="lib" path="libs/openai/kotlin-stdlib-2.4.20.jar"
        kind="lib" path="libs/openai/kotlin-stdlib-jdk8-2.4.20.jar"
        kind="lib" path="libs/openai/okhttp-5.5.0.jar"
        kind="lib" path="libs/openai/okio-3.18.2.jar"
        kind="lib" path="libs/openai/okio-jvm-3.18.2.jar"
        kind="lib" path="libs/openai/slf4j-api-2.1.0-alpha1.jar"
        kind="con" path="org.eclipse.jdt.launching.JRE_CONTAINER/org.eclipse.jdt.internal.debug.ui.launcher.StandardVMType/JavaSE-25"
        kind="con" path="org.eclipse.pde.core.requiredPlugins"
        kind="src" path="src"
        kind="src" path="connector/src"
        kind="lib" path="libs/snakeyaml-2.4.jar"
        kind="lib" path="libs/jackson-dataformat-yaml-2.20.0.jar"
        kind="lib" path="libs/deepseek-connector.jar"
        kind="lib" path="libs/anthropic-connector.jar"
        kind="output" path=".bin"
```
/answer ff50-152-151 allow
ReasoningToken: 470
Control Request:
```yaml
id: ff50-153-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - find test -name '*.java' | head -30
    - echo ---ECL; ls -d /home/user/Downloads/eclipse-committers-2025-06-R-linux-gtk-x86_64/eclipse/plugins 2>&1
  reason: "Testverzeichnis im Projektroot, vorhandene JDKs und Eclipse-Pfad prüfen (kein rag/resident, kein tools-Listing)"
```
/answer ff50-153-0 allow JDK ist 25 installiert
Control Request:
```yaml
id: ff50-154-153
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
        ---ECL
        /home/user/Downloads/eclipse-committers-2025-06-R-linux-gtk-x86_64/eclipse/plugins
```
/answer ff50-154-153 allow
ReasoningToken: 116
Control Request:
```yaml
id: ff50-155-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - head -40 test/xy/ai/workbench/eclipse/ConfigManagerAdapterTest.java
  reason: "JDK-Pfade, Quellstruktur und vorhandenen Test ansehen"
```
/answer ff50-155-0 allow
Control Request:
```yaml
id: ff50-156-155
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        package xy.ai.workbench.eclipse;

        import static org.junit.jupiter.api.Assertions.assertEquals;
        import static org.junit.jupiter.api.Assertions.assertNotNull;
        import static org.junit.jupiter.api.Assertions.assertNull;
        import static org.junit.jupiter.api.Assertions.assertTrue;
        import java.io.File;
        import java.lang.reflect.Method;
        import java.lang.reflect.Proxy;
        import java.nio.file.Path;
        import java.util.ArrayList;
        import java.util.HashMap;
        import java.util.List;
        import java.util.Map;
        import java.util.function.Consumer;
        import org.eclipse.core.resources.IFile;
        import org.eclipse.core.runtime.IPath;
        import org.eclipse.ui.IFileEditorInput;
        import org.eclipse.ui.IMemento;
        import org.eclipse.ui.texteditor.ITextEditor;
        import org.junit.jupiter.api.BeforeEach;
        import org.junit.jupiter.api.Test;
        import org.junit.jupiter.api.io.TempDir;
        import xy.ai.conscious.api.ext.IFileCache;
        import xy.ai.conscious.connector.mcp.MCPClient;
        import xy.ai.conscious.core.AgentProfile;
        import xy.ai.conscious.core.OutputMode;
        import xy.ai.conscious.model.CacheMode;
        import xy.ai.conscious.model.Capabilities;
        import xy.ai.conscious.model.Model;
        import xy.ai.conscious.model.Model.KeyPattern;
        import xy.ai.conscious.model.Reasoning;
        import xy.ai.workbench.ActiveEditorListener;

        /**
         * Tests the editor dependent configuration handling of
         * {@link ConfigManagerAdapter}: switching between editors, the default config
         * (used while no file editor is active), copy-on-write of editor configs and
         * persisting / restoring the default config.
         * <p>
```
/answer ff50-156-155 allow
Control Request:
```yaml
id: ff50-157-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "ls /usr/lib/jvm; echo \"JAVA_HOME=${JAVA_HOME:-}\"; command -v java javac"
  reason: JDK-Pfade einzeln abfragen
```
/answer ff50-157-0 deny Warum ist das notwendig? Die Referenzskripte haben doch funktioniert.
ReasoningToken: 25
Control Request:
```yaml
id: ff50-158-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - ls src connector/src; grep -n 'Bundle-ClassPath\|Bundle-RequiredExecutionEnvironment' META-INF/MANIFEST.MF
  reason: Quellordner und Manifest-Angaben
```
/answer ff50-158-0 deny Warum ist das notwendig?
Thinking:
Die Referenzskripte und `.classpath`/`pom.xml` reichen mir, also schreibe ich jetzt das Setup mit den Quellordnern `src` und `connector/src`, JDK 25 und den JARs aus `.classpath` plus den Eclipse-Plugin-JARs.


ReasoningToken: 9854
Control Request:
```yaml
id: ff50-159-0
toolName: ast_edit
arguments:
  create:
  - path: /home/user/xyan/xy.ai.workbench/scripts/common.sh
    source: |
      # shellcheck shell=bash
      # Shared helpers of build-compact.sh and test-compact.sh (sourced, never executed directly).
      #
      # Env (all optional):
      #   ECLIPSE_INSTALL_DIR  Eclipse installation providing the plugin jars (compile classpath)
      #   JAVA_HOME            JDK to use instead of the one on the PATH
      #   JAVA_RELEASE         passed to javac as --release (default: none = JDK default)
      #   BUILD_DIR            output directory (default: <project>/build)
      #   SRC_DIRS             space separated production source dirs (default: "src connector/src", see .classpath)
      #   TEST_DIRS            space separated test source dirs (default: "test")
      #   JUNIT_JAR            JUnit console launcher (default: tools/junit-platform-console-standalone-6.1.3.jar)
      #   MAX_LINES            max. lines per summary section (default 15)
      #   DUMP_DIR             where detail dumps are written (default: ${TMPDIR:-/tmp})

      ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
      cd "$ROOT" || exit 2

      MAX_LINES="${MAX_LINES:-15}"
      DUMP_DIR="${DUMP_DIR:-${TMPDIR:-/tmp}}"
      BUILD_DIR="${BUILD_DIR:-$ROOT/build}"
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
  - path: /home/user/xyan/xy.ai.workbench/scripts/build-compact.sh
    source: |
      #!/usr/bin/env bash
      # Builds the Eclipse plugin classes with plain javac (no Maven) - token-saving for agents.
      #
      # Compiles all sources of the .classpath source folders (src, connector/src) against the
      # Eclipse plugin jars + the libraries of .classpath into build/classes (non-java resources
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

      classes="$BUILD_DIR/classes"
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
  - path: /home/user/xyan/xy.ai.workbench/scripts/test-compact.sh
    source: |
      #!/usr/bin/env bash
      # Runs the JUnit tests of the Eclipse plugin - token-saving for agents.
      #
      # Depends on the build: scripts/build-compact.sh runs first (a no-op if nothing changed).
      # The tests below test/ (mirroring the package structure of src/) are then compiled
      # against build/classes and executed with the JUnit Platform Console Launcher.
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
      build_classes="$BUILD_DIR/classes"

      setup_classpath

      mapfile -t test_sources < <(find "${TEST_LIST[@]}" -name '*.java' 2>/dev/null | sort)
      if [ "${#test_sources[@]}" -eq 0 ]; then
        echo "FAIL: no test sources found in ${TEST_DIRS:-test} below $ROOT"
        exit 2
      fi

      mkdir -p "$DUMP_DIR"
      work="$(mktemp -d "$DUMP_DIR/junit-test-XXXXXX")" || exit 2
      trap 'rm -rf "$work"' EXIT
      test_classes="$BUILD_DIR/test-classes"
      rm -rf "$test_classes"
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
  reason: "Neues Build-/Test-Setup anlegen (ohne Maven): gemeinsame Hilfsfunktionen, build-compact.sh und test-compact.sh. overwrite=false, damit nichts Vorhandenes überschrieben wird."
```
/answer ff50-159-0 allow
Text:
 Jetzt mache ich die Skripte ausführbar und starte den Build.
ReasoningToken: 88
Control Request:
```yaml
id: ff50-15a-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - chmod +x scripts/build-compact.sh scripts/test-compact.sh
    - bash -n scripts/common.sh && bash -n scripts/build-compact.sh && bash -n scripts/test-compact.sh && echo SYNTAX_OK
    - time scripts/build-compact.sh; echo EXIT=$?
  reason: "Skripte ausführbar machen, Syntax prüfen und Build im Compact-Modus ausführen"
```
/answer ff50-15a-0 allow
Control Request:
```yaml
id: ff50-15b-15a
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        SYNTAX_OK
        OK: build successful (427 classes in /home/user/xyan/xy.ai.workbench/build/classes) (2 warnings, details: /tmp/build-dump-20261202-141219.log)
        EXIT=0
      stderr: "\nreal\t0m5.172s\nuser\t0m28.978s\nsys\t0m1.243s\n"
```
/answer ff50-15b-15a allow
Text:
 Der Build läuft durch. Ich sehe mir die zwei Warnungen an und teste den Up-to-date-Pfad und den Testlauf.
ReasoningToken: 32
Control Request:
```yaml
id: ff50-15c-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - grep -n -A3 'MISSING\|warning' /tmp/build-dump-20261202-141219.log | cut -c1-200 | head -20
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - sleep 8; scripts/build-compact.sh; echo EXIT=$?
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - sleep 10; scripts/test-compact.sh; echo EXIT=$?
  reason: "Warnungen im Dump prüfen, zweiten Build (up-to-date) und Testlauf ausführen"
```
/answer ff50-15c-0 allow
Control Request:
```yaml
id: ff50-15d-15c
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        497:src/xy/ai/workbench/editor/drag/IncludeDropSupport.java:56: warning: [removal] TypedListener in org.eclipse.swt.widgets has been deprecated and marked for removal
        498-      if (listener instanceof TypedListener typed && typed.getEventListener() instanceof DropTargetListener drop)
        499-                              ^
        500:src/xy/ai/workbench/editor/drag/IncludeDropSupport.java:56: warning: [removal] getEventListener() in TypedListener has been deprecated and marked for removal
        501-      if (listener instanceof TypedListener typed && typed.getEventListener() instanceof DropTargetListener drop)
        502-                                                          ^
        503:2 warnings
    - index: 1
      stdout: |
        OK: build up to date (/home/user/xyan/xy.ai.workbench/build/classes)
        EXIT=0
    - index: 2
      stdout: |
        FAIL (exit 1): 11 failed, 5 passed - 0 errors, 0 warnings
        Failed tests:
          ConfigManagerAdapterTest:changeInDefaultConfig_doesNotAffectExistingEditorConfig() => org.opentest4j.AssertionFailedError: expected: <free A> but was: <changed default> @ ConfigManagerAdapterTest.java:288
          ConfigManagerAdapterTest:loadConfig_withActiveEditor_changesDefaultButKeepsEditorConfig() => org.opentest4j.AssertionFailedError: expected: <persisted> but was: <free A> @ ConfigManagerAdapterTest.java:349
          ConfigManagerAdapterTest:loadConfig_withoutPersistedData_keepsAllConfigs() => org.opentest4j.AssertionFailedError: expected: <default> but was: <free A> @ ConfigManagerAdapterTest.java:366
          ConfigManagerAdapterTest:editorConfigs_areIndependentOfEachOther() => org.opentest4j.AssertionFailedError: expected: <free A> but was: <free B> @ ConfigManagerAdapterTest.java:219
          ConfigManagerAdapterTest:switchEditor_notifiesObserversWithValuesOfTargetConfig() => org.opentest4j.AssertionFailedError: expected: <[0.9]> but was: <[]> @ ConfigManagerAdapterTest.java:178
          ConfigManagerAdapterTest:switchToEditorsWithoutResolvableFile_usesDefaultConfig() => org.opentest4j.AssertionFailedError: expected: <default> but was: <free A> @ ConfigManagerAdapterTest.java:208
          ConfigManagerAdapterTest:returningToEditor_restoresAllItsValues() => org.opentest4j.AssertionFailedError: expected: <0.8> but was: <0.2> @ ConfigManagerAdapterTest.java:235
          ConfigManagerAdapterTest:switchToSameEditor_isIgnored() => org.opentest4j.AssertionFailedError: expected: <1> but was: <0> @ ConfigManagerAdapterTest.java:196
          ConfigManagerAdapterTest:saveAndLoad_roundTripOfDefaultConfig_ignoresEditorConfigs() => org.opentest4j.AssertionFailedError: expected: <0.3> but was: <0.0> @ ConfigManagerAdapterTest.java:380
          ConfigManagerAdapterTest:firstChangeInEditor_createsOwnConfig_defaultStaysUnchanged() => org.opentest4j.AssertionFailedError: expected: <default> but was: <free A> @ ConfigManagerAdapterTest.java:262
          ConfigManagerAdapterTest:loadConfig_restoresDefaultConfig() => org.opentest4j.AssertionFailedError: expected: <persisted> but was: <null> @ ConfigManagerAdapterTest.java:326
        Full details: /tmp/junit-test-dump-20261202-141310.log
        EXIT=1
```
/answer ff50-15d-15c allow
Thinking:
Die Einrichtung läuft; die 11 Fehlschläge sind Assertion-Fehler im Test. Als Nächstes prüfe ich den Verbose-Modus, die Testauswahl und die Verweise auf das alte `build.sh` sowie den `.gitignore`-Eintrag für `build/`.


ReasoningToken: 184
Control Request:
```yaml
id: ff50-15e-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - scripts/test-compact.sh -v --select-method 'xy.ai.workbench.eclipse.ConfigManagerAdapterTest#switchToSameEditor_isIgnored' 2>&1 | cut -c1-160 | head -30
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - grep -rn 'build\.sh' --include='*.md' --include='*.json' --include='*.xml' --include='*.sh' --include='*.txt' . --exclude-dir=build --exclude-dir=.git --exclude-dir=tools 2>/dev/null | cut -c1-160 | head; echo ---; cat .gitignore
  reason: Verbose-Modus und --select-method testen; Referenzen auf build.sh und .gitignore prüfen (ohne git)
```
/answer ff50-15e-0 allow
Control Request:
```yaml
id: ff50-15f-15e
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build up to date (/home/user/xyan/xy.ai.workbench/build/classes)
        FAIL (exit 1): 1 failed, 0 passed - 0 errors, 0 warnings
        Failed tests:
          ConfigManagerAdapterTest:switchToSameEditor_isIgnored() => org.opentest4j.AssertionFailedError: expected: <1> but was: <0> @ ConfigManagerAdapterTest.java:196
        --- compiler output ---
        --- test stdout ---
        ╷
        ├─ JUnit Platform Suite ✔
        ├─ JUnit Jupiter ✔
        │  └─ ConfigManagerAdapterTest ✔
        │     └─ switchToSameEditor_isIgnored() ✘ expected: <1> but was: <0>
        └─ JUnit Vintage ✔

        Failures (1):
          JUnit Jupiter:ConfigManagerAdapterTest:switchToSameEditor_isIgnored()
            MethodSource [className = 'xy.ai.workbench.eclipse.ConfigManagerAdapterTest', methodName = 'switchToSameEditor_isIgnored', methodParameterTypes = '']
            => org.opentest4j.AssertionFailedError: expected: <1> but was: <0>
               org.junit.jupiter.api.Assertions.assertEquals(Assertions.java:569)
               xy.ai.workbench.eclipse.ConfigManagerAdapterTest.switchToSameEditor_isIgnored(ConfigManagerAdapterTest.java:196)

        Test run finished after 1593 ms
        [         4 containers found      ]
        [         0 containers skipped    ]
        [         4 containers started    ]
        [         0 containers aborted    ]
        [         4 containers successful ]
        [         0 containers failed     ]
        [         1 tests found           ]
        [         0 tests skipped         ]
        [         1 tests started         ]
    - index: 1
      stdout: "./build.sh:7:#   ./build.sh                 -> mvn clean package\n./build.sh:8:#   ./build.sh clean verify    -> any other Maven goals/args are passed through\n./build.sh:15:# Override with: ECLIPSE_INSTALL_DIR=/path/to/eclipse ./build.sh\n./build.sh:41:\techo \"  JAVA_HOME=/usr/lib/jvm/java-21-openjdk-amd64 ./build.sh\" >&2\n./commands.json:3:    \"build\": {\"script\": \"build.sh\", \"spill_to_disk\": false}\n./project/compact_build.md:3:Das bisherige Skript `/home/user/xyan/xy.ai.workbench/build.sh` dient als Vorlage und soll ersetzt werden\n./project/compact_build.md:21:    - cat build.sh\n./project/compact_build.md:27:  reason: \"build.sh, test-compact.sh und Projektstruktur ansehen\"\n./project/compact_build.md:64:    - cat build.sh\n./project/compact_build.md:78:      stdout: \"#!/usr/bin/env bash\\n#\\n# Builds XY.AI.Workbench\\n# It also computes the compile classpath itself.\\n#\\n# Usage:\\n#\n---\n/.bin/\n/target/\n/tools/\n.colgrep/\n/bin/\n/project/temp*\n/.claude/\n/libs/**/*.jar\n/ast-engines/java/src/xy/ai/mcpc/ast/openapi/**/*\n/mcpc/src/xy/ai/mcpc/ast/openapi/**/*\n.pydevproject"
```
/answer ff50-15f-15e allow
Text:
 `commands.json` verweist auf `build.sh` als „build“-Kommando. Das ist eine direkte Abhängigkeit vom Skript, das ich ersetzen soll. Ich lese die Datei, bevor ich etwas ändere.
ReasoningToken: 173
Control Request:
```yaml
id: ff50-160-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - cat commands.json
  reason: "commands.json lesen, da sie auf das zu ersetzende build.sh verweist"
```
/answer ff50-160-0 allow
Control Request:
```yaml
id: ff50-161-160
result:
  structuredContent:
    results:
    - index: 0
      stdout: |-
        {
          "commands": {
            "build": {"script": "build.sh", "spill_to_disk": false}
          }
        }
```
/answer ff50-161-160 allow
Text:
 Ich stelle die Verweise um, entferne das alte `build.sh` und trage `build/` in `.gitignore` ein.
ReasoningToken: 72
Control Request:
```yaml
id: ff50-162-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "printf '{\\n  \"commands\": {\\n    \"build\": {\"script\": \"scripts/build-compact.sh\", \"spill_to_disk\": false},\\n    \"test\": {\"script\": \"scripts/test-compact.sh\", \"spill_to_disk\": false}\\n  }\\n}' > commands.json"
    - rm build.sh
    - grep -qx '/build/' .gitignore || printf '\n/build/\n' >> .gitignore
    - cat commands.json; echo; tail -3 .gitignore; ls scripts
  reason: "commands.json auf neue Skripte umstellen, build.sh entfernen, build/ in .gitignore eintragen und Ergebnis prüfen"
```
/answer ff50-162-0 allow Nein kein `build/` gebaut werden soll in `.bin`
Control Request:
```yaml
id: ff50-163-162
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        {
          "commands": {
            "build": {"script": "scripts/build-compact.sh", "spill_to_disk": false},
            "test": {"script": "scripts/test-compact.sh", "spill_to_disk": false}
          }
        }
        /mcpc/src/xy/ai/mcpc/ast/openapi/**/*
        .pydevproject
        /build/
        build-compact.sh
        common.sh
        op-revert.sh
        op-snapshot.sh
        test-compact.sh
```
/answer ff50-163-162 allow
Thinking:
Ich lege die Ausgabe nach `.bin` und entferne dafür den `.gitignore`-Eintrag und das erzeugte `build/`-Verzeichnis. Anschließend prüfe ich den Inhalt von `.bin`, damit mein Skript dort nichts Fremdes löscht.


ReasoningToken: 527
Control Request:
```yaml
id: ff50-164-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - "sed -i '/^\\/build\\/$/d' .gitignore && sed -i -e :a -e '/^\\n*$/{$d;N;ba' -e '}' .gitignore; tail -2 .gitignore"
    - rm -rf build
    - ls -la .bin | head -20; find .bin -maxdepth 2 | head -20; find .bin -name '*.class' | wc -l
  reason: /build/-Eintrag und build/-Verzeichnis zurücknehmen; Inhalt von .bin ansehen (oberste Ebene)
```
/answer ff50-164-0 allow Das sckript kann dort fremdes löschen, es sit das build verzeichnis
Control Request:
```yaml
id: ff50-165-164
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        /mcpc/src/xy/ai/mcpc/ast/openapi/**/*
        .pydevproject
        total 12
        drwxrwxr-x  3 user user 4096 Dec  2 12:24 .
        drwxrwxr-x 23 user user 4096 Dec  2 14:15 ..
        drwxrwxr-x  3 user user 4096 Dec  2 12:24 xy
        .bin
        .bin/xy
        .bin/xy/ai
        412
```
/answer ff50-165-164 allow
Thinking:
Ich baue als Nächstes nach `.bin` im Eclipse-Layout, wobei das Verzeichnis bei jedem Build geleert wird, und die Tests kompiliere ich separat in ein Arbeitsverzeichnis.


ReasoningToken: 400
Control Request:
```yaml
id: ff50-166-0
toolName: ast_edit
arguments:
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/scripts/common.sh
    id: c1
    old_text: "#   BUILD_DIR            output directory (default: <project>/build)"
    new_text: "#   BUILD_DIR            output directory, emptied on every rebuild (default: <project>/.bin)"
  - path: /home/user/xyan/xy.ai.workbench/scripts/common.sh
    id: c2
    old_text: "BUILD_DIR=\"${BUILD_DIR:-$ROOT/build}\""
    new_text: "BUILD_DIR=\"${BUILD_DIR:-$ROOT/.bin}\""
  - path: /home/user/xyan/xy.ai.workbench/scripts/build-compact.sh
    id: b1
    old_text: into build/classes (non-java resources
    new_text: into .bin (non-java resources
  - path: /home/user/xyan/xy.ai.workbench/scripts/build-compact.sh
    id: b2
    old_text: classes="$BUILD_DIR/classes"
    new_text: classes="$BUILD_DIR"
  - path: /home/user/xyan/xy.ai.workbench/scripts/test-compact.sh
    id: t1
    old_text: "# against build/classes and executed"
    new_text: "# against .bin and executed"
  - path: /home/user/xyan/xy.ai.workbench/scripts/test-compact.sh
    id: t2
    old_text: build_classes="$BUILD_DIR/classes"
    new_text: build_classes="$BUILD_DIR"
  - path: /home/user/xyan/xy.ai.workbench/scripts/test-compact.sh
    id: t3
    old_text: |-
      test_classes="$BUILD_DIR/test-classes"
      rm -rf "$test_classes"
      mkdir -p
    new_text: |-
      test_classes="$work/test-classes"
      mkdir -p
  reason: "Ausgabeverzeichnis auf .bin umstellen (Klassen direkt in .bin), Testklassen in temporäres Arbeitsverzeichnis"
```
/answer ff50-166-0 allow
Control Request:
```yaml
id: ff50-167-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - bash -n scripts/test-compact.sh && scripts/build-compact.sh -c; echo EXIT=$?; scripts/test-compact.sh | head -4 | cut -c1-200; ls -a .bin | head; ls -d build 2>&1 | head -1
  reason: Build und Test mit neuem Ausgabeverzeichnis .bin erneut prüfen
```
/answer ff50-167-0 allow
Control Request:
```yaml
id: ff50-168-167
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        OK: build successful (427 classes in /home/user/xyan/xy.ai.workbench/.bin) (2 warnings, details: /tmp/build-dump-20261202-141636.log)
        EXIT=0
        FAIL (exit 1): 11 failed, 5 passed - 0 errors, 0 warnings
        Failed tests:
          ConfigManagerAdapterTest:changeInDefaultConfig_doesNotAffectExistingEditorConfig() => org.opentest4j.AssertionFailedError: expected: <free A> but was: <changed default> @ ConfigManagerAdapterTest.ja
          ConfigManagerAdapterTest:loadConfig_withActiveEditor_changesDefaultButKeepsEditorConfig() => org.opentest4j.AssertionFailedError: expected: <persisted> but was: <free A> @ ConfigManagerAdapterTest.j
        .
        ..
        .build-signature
        xy
        ls: cannot access 'build': No such file or directory
```
/answer ff50-168-167 allow
Result Stats: id=e7d3d32c-d5a1-422c-9c03-463503bc38dd, total: 88782, in: 42, out: 31616, reason: 0, read: 637929, write: 57124, start: 1796217454998, end: 1796217465315, time: 10271, total: 280395, io: 0, control: 46, sent: 0, recv: 284
Das neue Setup ist fertig und läuft. Der Build ist in Ordnung, der Testlauf meldet 11 von 16 Tests als fehlgeschlagen.

## Neue Dateien in `scripts/`
| Datei | Aufgabe |
|---|---|
| `build-compact.sh` | Baut mit reinem `javac` (kein Maven). |
| `test-compact.sh` | Ruft den Build auf, kompiliert die Tests aus `test/` und startet JUnit. |
| `common.sh` | Gemeinsame Funktionen: Classpath, Diagnose-Auswertung und Zusammenfassungen. |

- **Build:** Quellen sind `src` und `connector/src` aus der `.classpath`. Der Classpath besteht aus den Eclipse-Plugin-JARs und den `lib`-Einträgen der `.classpath`. Die Klassen landen direkt in `.bin`.
- **Test und Build:** `test-compact.sh` baut immer zuerst. Ein unveränderter Stand wird übersprungen, was etwa eine Sekunde kostet. Ein Fehler im Build bricht den Testlauf ab.
- **Zwei Detailstufen:** Standardmäßig gibt es eine Zeile wie `OK: 427 classes …` oder `FAIL …` mit kurzen Abschnitten und dem Pfad zum vollständigen Dump. Mit `-v` kommen die Setup-Infos, die komplette Compiler-Ausgabe und der JUnit-Baum dazu.
- **Optionen:** `-c` erzwingt einen Neubau. Weitere Argumente gehen wie bei der Vorlage an den JUnit-Launcher, zum Beispiel `--select-class …` oder `--select-method …`.
- **Umgebung:** `ECLIPSE_INSTALL_DIR`, `JAVA_HOME`, `BUILD_DIR`, `TEST_DIRS` und `MAX_LINES` lassen sich per Umgebungsvariable überschreiben.
- **JAR-Reihenfolge:** Beim Testlauf steht das JUnit-JAR zuerst, damit die älteren JUnit-Bundles aus Eclipse es nicht überlagern.
- **Lange Classpaths:** Der Eclipse-Classpath ist sehr lang. Er geht deshalb über Argument-Dateien (`@file`) an `javac` und `java`.

## Weitere Änderungen
- `build.sh` ist gelöscht.
- `commands.json` zeigt jetzt mit `build` auf `scripts/build-compact.sh`. Neu ist ein Eintrag `test`, der auf `scripts/test-compact.sh` zeigt.

## Ergebnisse
- **Build:** Er läuft in etwa 5 Sekunden durch (427 Klassen). Es gibt 2 Warnungen zu `TypedListener` (`[removal]`) in `IncludeDropSupport.java:56`. Details stehen im Dump.
- **Tests:** In `ConfigManagerAdapterTest` schlagen 11 von 16 Tests mit Assertion-Fehlern fehl. Das ist kein Setup-Problem. Entweder erwartet der Test Verhalten, das der Produktivcode noch nicht hat, oder der Test hat einen Fehler. Das habe ich nicht untersucht.

## Offene Punkte
- Der Test liegt in `test/xy/ai/workbench/eclipse/`, wo das Skript ihn findet. Den Test unter `rag/resident/tests` aus Ihrer ersten Nachricht habe ich nicht angesehen, weil Sie ihn später als nicht relevant bezeichnet haben. Weitere Testordner lassen sich über `TEST_DIRS="test rag/resident/tests"` ergänzen.
- Ob die Java-Version zu `JavaSE-25` aus der `.classpath` passt, habe ich nicht geprüft. Der Build lief mit dem JDK im `PATH`. Ein `--release` setzen Sie bei Bedarf über `JAVA_RELEASE`.
Es läuft ohne Maven, warum?
Result Stats: id=e7d3d32c-d5a1-422c-9c03-463503bc38dd, total: 91227, in: 44, out: 32577, reason: 219, read: 695053, write: 58606, start: 1796217517541, end: 1796217526148, time: 8564, total: 288959, io: 0, control: 43, sent: 1, recv: 173
SystemInit:  id=e7d3d32c-d5a1-422c-9c03-463503bc38dd, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
ReasoningToken: 219
Das war meine Entscheidung. Ich hatte dafür drei Gründe:

1. **Ihr Hinweis:** Sie schrieben, der Maven-Build werde nicht für das produktive Plugin verwendet. Er dient also nur dazu, zu prüfen, ob alles kompiliert, und die Tests auszuführen.
2. **Was Maven im `pom.xml` tat:** Es startete nur `javac` in einem geforkten Prozess mit dem Classpath, den `build.sh` zusammenbaute (`-Dcompile.classpath`). Eine Abhängigkeitsauflösung gab es nicht, denn die JARs kommen aus dem Eclipse-Verzeichnis und aus `libs/`. Maven brachte hier also nur Startzeit, Plugin-Downloads und den Ordner `tools/apache-maven-3.9.16`.
3. **Die Vorlage:** `test-compact.sh` ruft `javac` und den JUnit-Console-Launcher direkt auf. Der Test-Teil musste ohnehin ohne Maven laufen. Ein gemeinsamer Build ohne Maven hält beide Teile einheitlich und vermeidet einen zweiten Mechanismus.

**Was dadurch fehlt:** Der `package`-Schritt aus dem `pom.xml` ist nicht mehr dabei. Das heißt: kein JAR mit dem `META-INF/MANIFEST.MF` und keine Plugin-Struktur mit `plugin.xml`, `icons/` und `libs/`. Wenn Sie das Maven-Packaging noch brauchen, bleibt es bei `pom.xml` und `tools/apache-maven-3.9.16`. Ich habe beides nicht angefasst. Nur der Aufruf über `build.sh` ist weggefallen.

Falls Sie Maven doch als Build wollen, kann ich `build-compact.sh` darauf umstellen. Es würde dann den gleichen Classpath an Maven übergeben und die Ausgabe auf dieselbe Kompaktform kürzen. Der Testlauf bliebe so wie jetzt.
Nein ich brauche das Packaging nicht aber ich war dann wohl der irrigen Annahme der Maven build würde mehr vom Eclipse Style Deployment abbilden und wäre so sicher. Wenn Maven keinen wirklichen Mehrwert aht kann es weg.
SystemInit:  id=e7d3d32c-d5a1-422c-9c03-463503bc38dd, cwd=/home/user/xyan/xy.ai.workbench, model=claude-sonnet-5-5
Text:
 Ich suche zuerst, was auf Maven verweist, bevor ich etwas lösche.
ReasoningToken: 332
Control Request:
```yaml
id: ff50-169-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - grep -rIn 'apache-maven\|\bmvn\b\|MAVEN_HOME' . --exclude-dir=.git --exclude-dir=.bin --exclude-dir=project --exclude-dir=node_modules --exclude-dir=tools 2>/dev/null | cut -c1-170 | head -20
    - echo ---POM; grep -rIln 'pom\.xml' . --exclude-dir=.git --exclude-dir=.bin --exclude-dir=project --exclude-dir=tools 2>/dev/null | head
    - echo ---TOOLS; ls -d tools/apache-maven* 2>&1; du -sh tools/apache-maven* 2>/dev/null
  reason: "Verweise auf Maven/pom.xml/apache-maven im Projekt finden, bevor gelöscht wird"
```
/answer ff50-169-0 allow
Control Request:
```yaml
id: ff50-16a-169
result:
  structuredContent:
    results:
    - index: 0
      stdout_file: /tmp/mcpc-stdout-s7c3vpm9.log
      stdout_file_stats:
        path: /tmp/mcpc-stdout-s7c3vpm9.log
        size_bytes: 3745
        lines: 34
        words: 53
        complexity: 0.59
        created: 2026-12-02T13:20:34.378628+00:00
        modified: 2026-12-02T13:20:34.378628+00:00
        accessed: 2026-12-02T13:20:34.378628+00:00
        line_length_max: 170
        line_length_min: 6
        line_length_avg: 109.15
        words_per_line_avg: 1.56
        checksum: 9fd13d2e8ad5533fdca867282938b07a1e358b208eaf6bccf577dec879c45626
      warnings:
      - "STDOUT limit of characters exceeded, output saved to `/tmp/mcpc-stdout-s7c3vpm9.log`. Reduce the resulting token amount: filter it with targeted commands (grep, head, tail, awk, ast_outline)."
```
/answer ff50-16a-169 allow
Control Request:
```yaml
id: ff50-16b-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - grep -rIl 'apache-maven\|\bmvn\b\|MAVEN_HOME' . --exclude-dir=.git --exclude-dir=.bin --exclude-dir=project --exclude-dir=tools 2>/dev/null | head -15
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - grep -rIl 'pom\.xml' . --exclude-dir=.git --exclude-dir=.bin --exclude-dir=project --exclude-dir=tools 2>/dev/null | head -15
  - cwd: /home/user/xyan/xy.ai.workbench
    script:
    - ls -d tools/apache-maven* 2>&1
  reason: "Gleiche Suche, Ausgabe aufgeteilt und gefiltert"
```
/answer ff50-16b-0 allow
Control Request:
```yaml
id: ff50-16c-16b
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        ./rag/.claude/logs/579b574d-d32a-416b-979e-c9becbc3ed48.json
        ./libs/update.sh
        ./libs/pom.xml
        ./.claude/logs/2e791850-c2a4-4a6d-9f49-987577e12fd4.json
        ./.claude/logs/d3240d26-142e-468a-b968-7ca77d9778df.json
        ./.claude/logs/c870ce7e-3769-4e51-b17e-17c813daafed.json
        ./.claude/logs/e7d3d32c-d5a1-422c-9c03-463503bc38dd.json
        ./.claude/logs/75d8349a-2a5a-4b98-b51a-022ce0b6746c.json
        ./.claude/logs/8aa84559-acc2-4358-bc1d-d236fe6b2f6d.json
        ./.claude/logs/2f11b0f0-0cae-44e5-bb1a-9481a05b2937.json
        ./.claude/logs/6ef83f28-b15d-41a9-9aee-07ab4fa60e48.json
        ./.claude/logs/tool_deny.260906.log
        ./mcpc/.claude/logs/d3240d26-142e-468a-b968-7ca77d9778df.json.log
        ./mcpc/.claude/logs/73ad0426-944b-49a7-9967-d6b821843b44.json.log
        ./mcpc/.claude/logs/8aa84559-acc2-4358-bc1d-d236fe6b2f6d.json.log
    - index: 1
      stdout: |
        ./libs/update.sh
        ./.claude/logs/045c448e-1cca-4d8e-83f8-baba1783db2e.json
        ./.claude/logs/9094570d-5ada-47d9-8eb2-9526e7372558.json
        ./.claude/logs/63a1832f-b805-4143-825f-beb0cbb93add.json
        ./.claude/logs/tool_deny.260909.log
        ./.claude/logs/2e791850-c2a4-4a6d-9f49-987577e12fd4.json
        ./.claude/logs/70f2bde2-8223-4601-85b8-8b2123e0e9ea.json
        ./.claude/logs/7f9f0cdd-4630-492a-aae4-84f897630aab.json
        ./.claude/logs/12eec159-08e6-48fd-8dc9-11786904b56a.json
        ./.claude/logs/fa5e701b-9559-427a-aac9-d278afa3d8be.json
        ./.claude/logs/72953a67-2c9b-4982-bf25-b0324c49760c.json
        ./.claude/logs/e685c04a-0d00-4569-a8f2-863c8f59b014.json
        ./.claude/logs/a9d27e88-a749-4fdb-b2ac-1ef057f5ee81.json
        ./.claude/logs/835eb828-1b92-478e-beaf-958bb86db69d.json
        ./.claude/logs/41adf13e-6b92-4186-b91d-21fbfa663bce.json
    - index: 2
      stdout: |
        tools/apache-maven-3.9.16
```
/answer ff50-16c-16b allow Die Logs sind nicht relevant aber das Update script schon. Das läst dependencies via Maven auf also bleibt maven.
Text:
 Verstanden, `libs/update.sh` nutzt Maven für die Dependencies. Maven und `tools/apache-maven-3.9.16` bleiben also. Ich prüfe, ob `update.sh` auch das `pom.xml` im Projektroot braucht.
ReasoningToken: 167
Control Request:
```yaml
id: ff50-16d-0
toolName: bash
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/libs
    script:
    - grep -n 'pom\|mvn\|maven\|MAVEN\|cd \|SCRIPT_DIR' update.sh | cut -c1-170
  reason: "libs/update.sh lesen: welche pom.xml und welches Maven wird verwendet"
```
/answer ff50-16d-0 allow
Control Request:
```yaml
id: ff50-16e-16d
result:
  structuredContent:
    results:
    - index: 0
      stdout: |
        4:# against the single libs/pom.xml, filtered per-directory by
        5:# allowed-artifacts.txt (whitelist). Not a build; no `mvn install`.
        13:#                        libs/pom.xml to their newest release (versions-maven-
        16:# Version bump workflow: edit libs/pom.xml (<dependencies>/<dependencyManagement>),
        24:LIBS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
        25:MVN="$LIBS_DIR/../tools/apache-maven-3.9.16/bin/mvn"
        26:POM="$LIBS_DIR/pom.xml"
        33:  echo "Fehler: Keine zentrale pom.xml unter $POM gefunden" >&2
        80:    rm -f "$LIBS_DIR/pom.xml.versionsBackup"
```
/answer ff50-16e-16d allow
Result Stats: id=e7d3d32c-d5a1-422c-9c03-463503bc38dd, total: 98404, in: 52, out: 35101, reason: 326, read: 936616, write: 63251, start: 1796217695497, end: 1796217703439, time: 7900, total: 318285, io: 0, control: 42, sent: 0, recv: 143
ReasoningToken: 326
`libs/update.sh` verwendet nur `libs/pom.xml` und `tools/apache-maven-3.9.16`. Das `pom.xml` im Projektroot braucht das Skript nicht. Der Rest bleibt unverändert.

- **Bleibt:** `libs/pom.xml`, `libs/update.sh` und `tools/apache-maven-3.9.16` für das Aktualisieren der Dependencies.
- **Jetzt ungenutzt:** das `pom.xml` im Projektroot. Es war nur für den alten `build.sh` da. Auch `build.properties` gehört nicht dazu, denn das ist die Eclipse-PDE-Datei.

Zu Ihrer Annahme zum Eclipse-Deployment: Maven hätte das nicht besser abgebildet. Der Maven-Build bekam denselben Classpath (Eclipse-Plugin-JARs plus `libs/`) und rief `javac` auf. Das neue Setup tut das Gleiche. Echte Plugin-Auflösung über das `MANIFEST.MF` (OSGi) macht weder Maven noch das neue Setup. Sie stellt nur Eclipse selbst oder Tycho sicher. Das neue Setup prüft also dasselbe wie vorher: Der Code kompiliert gegen die Eclipse-API und die Tests laufen. Ob das Plugin in Eclipse tatsächlich startet, zeigt nur ein Start in Eclipse.

Soll ich das ungenutzte `pom.xml` im Projektroot löschen? Ich habe es noch nicht gelöscht, weil ich nicht sicher bin, ob Eclipse oder ein anderes Tool es verwendet.
