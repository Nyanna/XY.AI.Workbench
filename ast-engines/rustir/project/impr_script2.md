In `/home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh` müssen Punkte verbessert werden.

-`--rag-dir` ist falsch benannt nach einem spezifischen Beispielprojekt. Das Muss generisch. Es ist eher die Source. Ich glaube der ist auch Doppelt da source schon existiert. Das muss dann verbessert werden.

SystemInit:  id=22a4c278-5709-4294-b7ec-c182909456a7, cwd=/home/user/xyan/xy.ai.workbench/ast-engines/rustir, model=claude-opus-5-5
ReasoningToken: 10
Control Request:
```yaml
id: d713-a1-0
toolName: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
  reason: Read render.sh to understand --rag-dir and source handling
```
/answer d713-a1-0 allow
Control Request:
```yaml
id: d713-a2-a1
result:
  structuredContent:
    outline:
      results:
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        nodes:
        - id: MlT8Uu|21L5pW
          excert: "#!/usr/bin/env bash"
        - id: set
          excert: set -euo pipefail
        - id: Isx5Qt|mrmesN
          excert: "SCRIPT_DIR=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")\" && pwd)\""
        - id: TOTAL_STEPS
          excert: TOTAL_STEPS=5
        - id: OwmHjO|t7p49U
          excert: "# ---------------------------------------------------------------------------"
        - id: 4dwTBc|zERpJD
          excert: DEFAULT_RAG_DIR="$WORKBENCH_DIR/rag/resident"
        - id: LeQGPV|QT4kit
          excert: "RAG_DIR=\"${RAG_DIR:-$DEFAULT_RAG_DIR}\""
        - id: OwmHjO|jCSkF2
          excert: "# ---------------------------------------------------------------------------"
        - id: usage
          excert: "usage() {"
          children:
          - id: usage.djKIDq|9faE1h
            excert: usage
          - id: usage.MzrKwV|yj2gPn
            excert: "{"
            children:
            - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI
              excert: cat <<EOF
              children:
              - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.cat
                excert: cat
              - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj
                excert: <<EOF
                children:
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.gYfUBQ|JvJ80o
                  excert: EOF
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n
                  excert: "Usage: $(basename \"$0\") [options]"
                  children:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.fmh3QN|jsx35L
                    excert: $(basename "$0")
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.gorUPr|DTMSIP
                    excert: "[options]"
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.RiWGyC|407Dbg
                    excert: $DEFAULT_RAG_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.CLDKzO|VDM4y8
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.VcChxa|7OCM83
                    excert: $DEFAULT_PACKAGE
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.6Boy0D|HlM4SY
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.Nd3GmL|SOElUd
                    excert: $DEFAULT_PREFIX
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.4OCJfj|LOyakm
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.DMI8ms|4ciLYc
                    excert: $DEFAULT_TOOLCHAIN
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.STYI7A|uobbic
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.rDeDgk|s3a1Pk
                    excert: $DEFAULT_OUT_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.UD5gmZ|g6y4uD
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.v014FT|VJ3yJr
                    excert: $DEFAULT_RENDER_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.lyRshN|Dy15jx
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.klbKOl|5QG8F1
                    excert: $DEFAULT_CARGO_ARGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.mkrsJh|uvn99I
                    excert: '")'
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.yue4E2|H57Dbc
                    excert: $DEFAULT_CHECK_ARGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.RwcC7K|GnwZ4W
                    excert: '")'
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.rzsNR8|jGbcIx
                    excert: $DEFAULT_RUSTFLAGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.Dkbipn|kC7sKW
                    excert: '")'
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.6xn1Uf|lEN82C
                    excert: $DEFAULT_FOLD_BELOW
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.hEkwcr|3kl546
                    excert: )
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.gYfUBQ|JvJ80o_1
                  excert: EOF
        - id: die
          excert: "die() {"
        - id: require_value
          excert: "require_value() {"
        - id: parse_args
          excert: "parse_args() {"
        - id: resolve_paths
          excert: "resolve_paths() {"
        - id: OwmHjO|TwI3gS
          excert: "# ---------------------------------------------------------------------------"
        - id: step
          excert: "step() {"
        - id: rustir
          excert: "rustir() {"
        - id: OwmHjO|xX2xSM
          excert: "# ---------------------------------------------------------------------------"
        - id: check_object_names
          excert: "check_object_names() {"
        - id: build_driver
          excert: "build_driver() {"
        - id: collect_edges
          excert: "collect_edges() {"
        - id: obtain_edges
          excert: "obtain_edges() {"
        - id: render_sources
          excert: "render_sources() {"
        - id: check_render
          excert: "check_render() {"
        - id: print_summary
          excert: "print_summary() {"
        - id: OwmHjO|Y8XLGW
          excert: "# ---------------------------------------------------------------------------"
        - id: main
          excert: "main() {"
        - id: main_1
          excert: main "$@"
```
/answer d713-a2-a1 allow
ReasoningToken: 14
Control Request:
```yaml
id: d713-a3-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
  reason: Read full script content to see how RAG_DIR and source are used
```
/answer d713-a3-0 allow
Control Request:
```yaml
id: d713-a4-a3
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        nodes:
        - id: MlT8Uu|21L5pW
          excert: "#!/usr/bin/env bash"
        - id: set
          excert: set -euo pipefail
        - id: Isx5Qt|mrmesN
          excert: "SCRIPT_DIR=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")\" && pwd)\""
        - id: TOTAL_STEPS
          excert: TOTAL_STEPS=5
        - id: OwmHjO|t7p49U
          excert: "# ---------------------------------------------------------------------------"
        - id: 4dwTBc|zERpJD
          excert: DEFAULT_RAG_DIR="$WORKBENCH_DIR/rag/resident"
        - id: LeQGPV|QT4kit
          excert: "RAG_DIR=\"${RAG_DIR:-$DEFAULT_RAG_DIR}\""
        - id: OwmHjO|jCSkF2
          excert: "# ---------------------------------------------------------------------------"
        - id: usage
          excert: "usage() {"
          children:
          - id: usage.djKIDq|9faE1h
            excert: usage
          - id: usage.MzrKwV|yj2gPn
            excert: "{"
            children:
            - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI
              excert: cat <<EOF
              children:
              - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.cat
                excert: cat
              - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj
                excert: <<EOF
                children:
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.gYfUBQ|JvJ80o
                  excert: EOF
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n
                  excert: "Usage: $(basename \"$0\") [options]"
                  children:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.fmh3QN|jsx35L
                    excert: $(basename "$0")
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.gorUPr|DTMSIP
                    excert: "[options]"
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.RiWGyC|407Dbg
                    excert: $DEFAULT_RAG_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.CLDKzO|VDM4y8
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.VcChxa|7OCM83
                    excert: $DEFAULT_PACKAGE
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.6Boy0D|HlM4SY
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.Nd3GmL|SOElUd
                    excert: $DEFAULT_PREFIX
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.4OCJfj|LOyakm
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.DMI8ms|4ciLYc
                    excert: $DEFAULT_TOOLCHAIN
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.STYI7A|uobbic
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.rDeDgk|s3a1Pk
                    excert: $DEFAULT_OUT_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.UD5gmZ|g6y4uD
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.v014FT|VJ3yJr
                    excert: $DEFAULT_RENDER_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.lyRshN|Dy15jx
                    excert: )
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.klbKOl|5QG8F1
                    excert: $DEFAULT_CARGO_ARGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.mkrsJh|uvn99I
                    excert: '")'
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.yue4E2|H57Dbc
                    excert: $DEFAULT_CHECK_ARGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.RwcC7K|GnwZ4W
                    excert: '")'
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.rzsNR8|jGbcIx
                    excert: $DEFAULT_RUSTFLAGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.Dkbipn|kC7sKW
                    excert: '")'
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.6xn1Uf|lEN82C
                    excert: $DEFAULT_FOLD_BELOW
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.hEkwcr|3kl546
                    excert: )
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.gYfUBQ|JvJ80o_1
                  excert: EOF
        - id: die
          excert: "die() {"
        - id: require_value
          excert: "require_value() {"
        - id: parse_args
          excert: "parse_args() {"
        - id: resolve_paths
          excert: "resolve_paths() {"
        - id: OwmHjO|TwI3gS
          excert: "# ---------------------------------------------------------------------------"
        - id: step
          excert: "step() {"
        - id: rustir
          excert: "rustir() {"
        - id: OwmHjO|xX2xSM
          excert: "# ---------------------------------------------------------------------------"
        - id: check_object_names
          excert: "check_object_names() {"
        - id: build_driver
          excert: "build_driver() {"
        - id: collect_edges
          excert: "collect_edges() {"
        - id: obtain_edges
          excert: "obtain_edges() {"
        - id: render_sources
          excert: "render_sources() {"
        - id: check_render
          excert: "check_render() {"
        - id: print_summary
          excert: "print_summary() {"
        - id: OwmHjO|Y8XLGW
          excert: "# ---------------------------------------------------------------------------"
        - id: main
          excert: "main() {"
        - id: main_1
          excert: main "$@"
        warnings:
        - "ast_read fell back to ast_outline: no ids were given; returning the full outline of /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh instead."
```
/answer d713-a4-a3 allow
Control Request:
```yaml
id: d713-a5-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    ids:
    - Isx5Qt|mrmesN
    - TOTAL_STEPS
    - OwmHjO|t7p49U
    - 4dwTBc|zERpJD
    - LeQGPV|QT4kit
    - usage
    - die
    - require_value
    - parse_args
    - resolve_paths
    - step
    - rustir
    - check_object_names
    - build_driver
    - collect_edges
    - obtain_edges
    - render_sources
    - check_render
    - print_summary
    - main
  reason: Read full source of all top-level nodes in render.sh
```
/answer d713-a5-0 allow
Control Request:
```yaml
id: d713-a6-a5
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        nodes:
        - id: Isx5Qt|mrmesN
          type: statements
          code: |-
            SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
            RUSTIR_DIR="$(dirname "$SCRIPT_DIR")"
            WORKBENCH_DIR="$(cd "$RUSTIR_DIR/../.." && pwd)"
            DRIVER_DIR="$WORKBENCH_DIR/ast-engines/rustir-driver"
            DRIVER_BIN="$DRIVER_DIR/target/release/rustir-driver"
        - id: TOTAL_STEPS
          type: variable_assignment
          code: TOTAL_STEPS=5
        - id: OwmHjO|t7p49U
          type: statements
          code: |-
            # ---------------------------------------------------------------------------
            # Defaults (environment variables override, CLI arguments override both)
            # ---------------------------------------------------------------------------
        - id: 4dwTBc|zERpJD
          type: statements
          code: |-
            DEFAULT_RAG_DIR="$WORKBENCH_DIR/rag/resident"
            DEFAULT_PACKAGE="xy-ai-resident"
            DEFAULT_PREFIX="resident"
            DEFAULT_TOOLCHAIN="nightly-2026-11-25"
            DEFAULT_OUT_DIR="${TMPDIR:-/tmp}/rustir-project"
            DEFAULT_RENDER_DIR="$RUSTIR_DIR/testrag"
            DEFAULT_CARGO_ARGS="--lib --profile test"
            DEFAULT_CHECK_ARGS="--lib --profile test"
            DEFAULT_RUSTFLAGS="-A non_snake_case -A non_upper_case_globals"
            DEFAULT_FOLD_BELOW="200"
        - id: LeQGPV|QT4kit
          type: statements
          code: |-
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
            FOLD_BELOW="${RUSTIR_FOLD_BELOW:-$DEFAULT_FOLD_BELOW}"
        - id: usage
          type: function_definition
          excert: "usage() {"
          children:
          - id: usage.djKIDq|9faE1h
            type: word
            code: usage
          - id: usage.MzrKwV|yj2gPn
            type: compound_statement
            excert: "{"
            children:
            - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI
              type: redirected_statement
              excert: cat <<EOF
              children:
              - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.cat
                type: command
                code: cat
              - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj
                type: heredoc_redirect
                excert: <<EOF
                children:
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.gYfUBQ|JvJ80o
                  type: heredoc_start
                  code: EOF
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n
                  type: heredoc_body
                  excert: "Usage: $(basename \"$0\") [options]"
                  children:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.fmh3QN|jsx35L
                    type: command_substitution
                    code: $(basename "$0")
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.gorUPr|DTMSIP
                    type: heredoc_content
                    code: |2-
                       [options]

                      Render the sources of a Rust workspace through rustir:
                        1. check object names
                        2. build rustir-driver
                        3. run the compiler over the workspace and collect edges
                        4. render sources
                        5. optionally compile the rendered crate

                      Options:
                        --rag-dir DIR         Path to the workspace to analyse.
                                              [env: RAG_DIR]
                                              (default:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.RiWGyC|407Dbg
                    type: simple_expansion
                    code: $DEFAULT_RAG_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.CLDKzO|VDM4y8
                    type: heredoc_content
                    code: |-
                      )
                        --source-dir DIR      Directory containing the sources to render.
                                              [env: SOURCE_DIR]
                                              (default: <rag-dir>/src/resident)
                        --package NAME        Cargo package id of the workspace member to compile.
                                              [env: RAG_PACKAGE]
                                              (default:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.VcChxa|7OCM83
                    type: simple_expansion
                    code: $DEFAULT_PACKAGE
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.6Boy0D|HlM4SY
                    type: heredoc_content
                    code: |-
                      )
                        --prefix NAME         Object name prefix the driver records edges for.
                                              [env: RUSTIR_PREFIX]
                                              (default:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.Nd3GmL|SOElUd
                    type: simple_expansion
                    code: $DEFAULT_PREFIX
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.4OCJfj|LOyakm
                    type: heredoc_content
                    code: |-
                      )
                        --toolchain NAME      Rust toolchain used for the workspace and the render check.
                                              [env: RAG_TOOLCHAIN]
                                              (default:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.DMI8ms|4ciLYc
                    type: simple_expansion
                    code: $DEFAULT_TOOLCHAIN
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.STYI7A|uobbic
                    type: heredoc_content
                    code: |-
                      )
                        --out-dir DIR         Working directory for edges and the workspace target dir.
                                              [env: OUT_DIR]
                                              (default:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.rDeDgk|s3a1Pk
                    type: simple_expansion
                    code: $DEFAULT_OUT_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.UD5gmZ|g6y4uD
                    type: heredoc_content
                    code: |-
                      )
                        --render-dir DIR      Crate directory the sources are rendered into.
                                              [env: RENDER_DIR]
                                              (default:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.v014FT|VJ3yJr
                    type: simple_expansion
                    code: $DEFAULT_RENDER_DIR
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.lyRshN|Dy15jx
                    type: heredoc_content
                    code: |-
                      )
                        --cargo-args "ARGS"   Arguments passed to 'cargo check' for the workspace (space separated).
                                              [env: RAG_CARGO_ARGS]
                                              (default: "
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.klbKOl|5QG8F1
                    type: simple_expansion
                    code: $DEFAULT_CARGO_ARGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.mkrsJh|uvn99I
                    type: heredoc_content
                    code: |-
                      ")
                        --check-args "ARGS"   Arguments passed to 'cargo check' for the rendered crate (space separated).
                                              [env: RENDER_CHECK_ARGS]
                                              (default: "
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.yue4E2|H57Dbc
                    type: simple_expansion
                    code: $DEFAULT_CHECK_ARGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.RwcC7K|GnwZ4W
                    type: heredoc_content
                    code: |-
                      ")
                        --rustflags "FLAGS"   RUSTFLAGS used while collecting edges.
                                              [env: RUSTIR_RUSTFLAGS]
                                              (default: "
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.rzsNR8|jGbcIx
                    type: simple_expansion
                    code: $DEFAULT_RUSTFLAGS
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.Dkbipn|kC7sKW
                    type: heredoc_content
                    code: |-
                      ")
                        --fold-below LINES    Objects shorter than LINES lines with a single user are merged
                                              into that user; 0 keeps every object in its own module.
                                              [env: RUSTIR_FOLD_BELOW]
                                              (default:
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.6xn1Uf|lEN82C
                    type: simple_expansion
                    code: $DEFAULT_FOLD_BELOW
                  - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.hEkwcr|3kl546
                    type: heredoc_content
                    code: |
                      )
                        --reuse-edges         Reuse an existing edges file instead of recollecting.
                                              [env: REUSE_EDGES=1]
                                              (default: off)
                        --check               Compile the rendered crate after rendering.
                                              [env: RENDER_CHECK=1]
                                              (default: off)
                        -h, --help            Show this help and exit.
                - id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.gYfUBQ|JvJ80o_1
                  type: heredoc_end
                  code: EOF
        - id: die
          type: function_definition
          code: |-
            die() {
                echo "error: $*" >&2
                exit 1
            }
        - id: require_value
          type: function_definition
          code: |-
            require_value() {
                [ "$2" -ge 2 ] || die "option $1 requires a value (see --help)"
            }
        - id: parse_args
          type: function_definition
          code: |-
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
                        --fold-below)   require_value "$1" $#; FOLD_BELOW="$2";     shift 2 ;;
                        --reuse-edges)  REUSE_EDGES=1; shift ;;
                        --check)        RENDER_CHECK=1; shift ;;
                        -h|--help)      usage; exit 0 ;;
                        *)              usage >&2; die "unknown argument: $1" ;;
                    esac
                done
            }
        - id: resolve_paths
          type: function_definition
          code: |-
            resolve_paths() {
                SOURCE_DIR="${SOURCE_DIR:-$RAG_DIR/src/resident}"
                EDGES_FILE="$OUT_DIR/edges.txt"
                read -r -a CARGO_ARGS <<< "$CARGO_ARGS_STR"
                read -r -a CHECK_ARGS <<< "$CHECK_ARGS_STR"
            }
        - id: step
          type: function_definition
          code: |-
            step() {
                echo "[$1/$TOTAL_STEPS] $2"
            }
        - id: rustir
          type: function_definition
          code: |-
            rustir() {
                cargo run --quiet --manifest-path "$RUSTIR_DIR/Cargo.toml" -- "$@"
            }
        - id: check_object_names
          type: function_definition
          code: |-
            check_object_names() {
                step 1 "checking object names in $SOURCE_DIR"
                rustir parse "$SOURCE_DIR" > /dev/null
            }
        - id: build_driver
          type: function_definition
          code: |-
            build_driver() {
                step 2 "building rustir-driver"
                (cd "$DRIVER_DIR" && cargo build --release --quiet --target-dir "$DRIVER_DIR/target")
            }
        - id: collect_edges
          type: function_definition
          code: |-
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
        - id: obtain_edges
          type: function_definition
          code: |-
            obtain_edges() {
                if [ "$REUSE_EDGES" = "1" ] && [ -s "$EDGES_FILE" ]; then
                    step 2 "reusing $EDGES_FILE"
                    step 3 "skipped"
                else
                    build_driver
                    collect_edges
                fi
            }
        - id: render_sources
          type: function_definition
          code: |-
            render_sources() {
                step 4 "rendering sources into $RENDER_DIR/src"
                rustir render "$SOURCE_DIR" --edges "$EDGES_FILE" --out "$RENDER_DIR" --sources-only \
                    --fold-below "$FOLD_BELOW"
            }
        - id: check_render
          type: function_definition
          code: |-
            check_render() {
                if [ "$RENDER_CHECK" = "1" ]; then
                    step 5 "compiling $RENDER_DIR with toolchain $TOOLCHAIN"
                    (cd "$RENDER_DIR" && cargo "+$TOOLCHAIN" check "${CHECK_ARGS[@]}")
                else
                    step 5 "compile check skipped (use --check to enable)"
                fi
            }
        - id: print_summary
          type: function_definition
          code: |-
            print_summary() {
                echo "edges:  $EDGES_FILE ($(wc -l < "$EDGES_FILE") lines)"
                echo "output: $RENDER_DIR/src ($(find "$RENDER_DIR/src" -name '*.rs' | wc -l) modules)"
            }
        - id: main
          type: function_definition
          code: |-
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
```
/answer d713-a6-a5 allow
ReasoningToken: 862
Control Request:
```yaml
id: d713-a7-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/ast-engines
    pattern: rag-dir|RAG_DIR|RAG_PACKAGE|RAG_TOOLCHAIN|RAG_CARGO_ARGS|rag-target|render\.sh
    dir_exclude_mask:
    - target
    - node_modules
    - .git
    - testrag
    limit: 50
  reason: Find other references to --rag-dir / RAG_* env vars in docs or scripts that must be updated
```
/answer d713-a7-0 allow
Control Request:
```yaml
id: d713-a8-a7
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/ast-engines
```
/answer d713-a8-a7 allow
ReasoningToken: 78
Control Request:
```yaml
id: d713-a9-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: rag-dir|RAG_DIR|RAG_PACKAGE|RAG_TOOLCHAIN|RAG_CARGO_ARGS|rag-target|render\.sh
    dir_exclude_mask:
    - '**/target'
    - '**/node_modules'
    - '**/.git'
    file_include_mask:
    - '*.sh'
    - '*.md'
    - '*.toml'
    - '*.rs'
    - '*.json'
    - '*.yml'
    - '*.yaml'
    - Makefile
    - justfile
    limit: 50
  reason: "Retry search for references to rag-dir and RAG_* vars across workbench (previous search returned nothing, not even render.sh)"
```
/answer d713-a9-0 allow
Control Request:
```yaml
id: d713-aa-a9
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench
```
/answer d713-aa-a9 allow
Thinking:
Die Analyse ist abgeschlossen: `RAG_DIR` brauche ich nur für das `cd` vor `cargo check`, und Cargo findet den Workspace selbst, also reicht `--source-dir`. Als Nächstes prüfe ich kurz, ob `render.sh` selbst noch irgendwo verwiesen wird.


ReasoningToken: 49
Control Request:
```yaml
id: d713-ab-0
toolName: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts
    pattern: RAG_DIR
    limit: 5
  - directory:
    - /home/user/xyan/xy.ai.workbench
    pattern: rag-dir|RAG_PACKAGE|RAG_TOOLCHAIN|RAG_CARGO_ARGS|render\.sh
    limit: 30
  reason: "Verify search tool works by matching a known string in render.sh, then search workbench for other references"
```
/answer d713-ab-0 allow
Control Request:
```yaml
id: d713-ac-ab
result:
  structuredContent:
    search:
      results:
      - directory:
        - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts
      - directory:
        - /home/user/xyan/xy.ai.workbench
```
/answer d713-ac-ab allow
ReasoningToken: 26
Control Request:
```yaml
id: d713-ad-0
toolName: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/README.md
    regexp: rag-dir|RAG_|render\.sh
  reason: Search tool returns nothing; check rustir README for references to render.sh options instead
```
/answer d713-ad-0 deny
Text:
 Die Suche liefert keine Ergebnisse, deshalb beschränke ich mich auf das Skript. Nächster Schritt: Ich passe `render.sh` an.
ReasoningToken: 655
Control Request:
```yaml
id: d713-ae-0
toolName: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: 4dwTBc|zERpJD
    source: |-
      DEFAULT_SOURCE_DIR="$WORKBENCH_DIR/rag/resident/src/resident"
      DEFAULT_PACKAGE="xy-ai-resident"
      DEFAULT_PREFIX="resident"
      DEFAULT_TOOLCHAIN="nightly-2026-11-25"
      DEFAULT_OUT_DIR="${TMPDIR:-/tmp}/rustir-project"
      DEFAULT_RENDER_DIR="$RUSTIR_DIR/testrag"
      DEFAULT_CARGO_ARGS="--lib --profile test"
      DEFAULT_CHECK_ARGS="--lib --profile test"
      DEFAULT_RUSTFLAGS="-A non_snake_case -A non_upper_case_globals"
      DEFAULT_FOLD_BELOW="200"
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: LeQGPV|QT4kit
    source: |-
      SOURCE_DIR="${SOURCE_DIR:-$DEFAULT_SOURCE_DIR}"
      PACKAGE="${RUSTIR_PACKAGE:-$DEFAULT_PACKAGE}"
      PREFIX="${RUSTIR_PREFIX:-$DEFAULT_PREFIX}"
      TOOLCHAIN="${RUSTIR_TOOLCHAIN:-$DEFAULT_TOOLCHAIN}"
      OUT_DIR="${OUT_DIR:-$DEFAULT_OUT_DIR}"
      RENDER_DIR="${RENDER_DIR:-$DEFAULT_RENDER_DIR}"
      REUSE_EDGES="${REUSE_EDGES:-0}"
      RENDER_CHECK="${RENDER_CHECK:-0}"
      CARGO_ARGS_STR="${RUSTIR_CARGO_ARGS:-$DEFAULT_CARGO_ARGS}"
      CHECK_ARGS_STR="${RENDER_CHECK_ARGS:-$DEFAULT_CHECK_ARGS}"
      RUSTFLAGS_VALUE="${RUSTIR_RUSTFLAGS:-$DEFAULT_RUSTFLAGS}"
      FOLD_BELOW="${RUSTIR_FOLD_BELOW:-$DEFAULT_FOLD_BELOW}"
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: parse_args
    source: |-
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
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: resolve_paths
    source: |-
      resolve_paths() {
          [ -d "$SOURCE_DIR" ] || die "source directory not found: $SOURCE_DIR"
          EDGES_FILE="$OUT_DIR/edges.txt"
          read -r -a CARGO_ARGS <<< "$CARGO_ARGS_STR"
          read -r -a CHECK_ARGS <<< "$CHECK_ARGS_STR"
      }
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: collect_edges
    source: |-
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
  edit_block:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.gorUPr|DTMSIP
    old_text: |2-
        --rag-dir DIR         Path to the workspace to analyse.
                              [env: RAG_DIR]
    new_text: |2-
        --source-dir DIR      Directory containing the sources to render. Must lie inside
                              the Cargo workspace that contains --package.
                              [env: SOURCE_DIR]
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.RiWGyC|407Dbg
    old_text: $DEFAULT_RAG_DIR
    new_text: $DEFAULT_SOURCE_DIR
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.CLDKzO|VDM4y8
    old_text: |-
      )
        --source-dir DIR      Directory containing the sources to render.
                              [env: SOURCE_DIR]
                              (default: <rag-dir>/src/resident)
        --package NAME        Cargo package id of the workspace member to compile.
                              [env: RAG_PACKAGE]
    new_text: |-
      )
        --package NAME        Cargo package id of the workspace member to compile.
                              [env: RUSTIR_PACKAGE]
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.4OCJfj|LOyakm
    old_text: "[env: RAG_TOOLCHAIN]"
    new_text: "[env: RUSTIR_TOOLCHAIN]"
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.lyRshN|Dy15jx
    old_text: "[env: RAG_CARGO_ARGS]"
    new_text: "[env: RUSTIR_CARGO_ARGS]"
  reason: Remove project-specific --rag-dir/RAG_* naming; derive the Cargo workspace from --source-dir
```
/answer d713-ae-0 allow
Control Request:
```yaml
id: d713-af-ae
result:
  structuredContent:
    replace:
      results:
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: 4dwTBc|zERpJD
        new_id: sai5DH|70iPLA
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: LeQGPV|QT4kit
        new_id: vL9PzH|mCewY8
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: parse_args
        new_id: parse_args
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: resolve_paths
        new_id: resolve_paths
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: collect_edges
        new_id: collect_edges
    edit_block:
      results:
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.RiWGyC|407Dbg
        new_id: usage.MzrKwV|fbki0l.PVcQNR|9gLvxo.4KLIgU|kn0plD.CNYHLX|eH5Gcb.i0A542|6Q3L98
      errors:
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.gorUPr|DTMSIP
        error: "Text found in node but rejected: the edit would merge/split lines or break syntax there."
        reason: guard_rejected
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.CLDKzO|VDM4y8
        error: "Text found in node but rejected: the edit would merge/split lines or break syntax there."
        reason: guard_rejected
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.4OCJfj|LOyakm
        error: "Text found in node but rejected: the edit would merge/split lines or break syntax there."
        reason: guard_rejected
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        id: usage.MzrKwV|yj2gPn.PVcQNR|hygagI.4KLIgU|vl35cj.CNYHLX|j07x2n.lyRshN|Dy15jx
        error: "Text found in node but rejected: the edit would merge/split lines or break syntax there."
        reason: guard_rejected
```
/answer d713-af-ae allow
Text:
 Das Heredoc konnte nicht stückweise bearbeitet werden. Ich ersetze deshalb die ganze `usage`-Funktion.
ReasoningToken: 25
Control Request:
```yaml
id: d713-b0-0
toolName: ast_edit
arguments:
  replace:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    id: usage
    source: |-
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
        --source-dir DIR      Directory containing the sources to render. Must lie inside
                              the Cargo workspace that contains --package.
                              [env: SOURCE_DIR]
                              (default: $DEFAULT_SOURCE_DIR)
        --package NAME        Cargo package id of the workspace member to compile.
                              [env: RUSTIR_PACKAGE]
                              (default: $DEFAULT_PACKAGE)
        --prefix NAME         Object name prefix the driver records edges for.
                              [env: RUSTIR_PREFIX]
                              (default: $DEFAULT_PREFIX)
        --toolchain NAME      Rust toolchain used for the workspace and the render check.
                              [env: RUSTIR_TOOLCHAIN]
                              (default: $DEFAULT_TOOLCHAIN)
        --out-dir DIR         Working directory for edges and the workspace target dir.
                              [env: OUT_DIR]
                              (default: $DEFAULT_OUT_DIR)
        --render-dir DIR      Crate directory the sources are rendered into.
                              [env: RENDER_DIR]
                              (default: $DEFAULT_RENDER_DIR)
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
  reason: "Rewrite usage() help text: drop --rag-dir, document --source-dir as workspace anchor, rename RAG_* env vars"
```
/answer d713-b0-0 allow
Control Request:
```yaml
id: d713-b1-0
toolName: ast_retrieve
arguments:
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
    regexp: RAG_|rag-dir|rag-target
  reason: Verify no remaining RAG references in render.sh after edits
```
/answer d713-b1-0 allow
Control Request:
```yaml
id: d713-b2-b1
result:
  structuredContent:
    find:
      results:
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render.sh
        nodes: []
```
/answer d713-b2-b1 allow
Result Stats: id=22a4c278-5709-4294-b7ec-c182909456a7, total: 40386, in: 22, out: 9748, reason: 50, read: 200299, write: 30616, start: 1796117428310, end: 1796117440511, time: 12151, total: 126334, io: 0, control: 50, sent: 0, recv: 206
ReasoningToken: 50
Ich habe `--rag-dir` aus `render.sh` entfernt. Jetzt gibt nur noch `--source-dir` an, welches Projekt bearbeitet wird. Getestet habe ich das Skript nicht.

**Warum die Option doppelt war:** `RAG_DIR` wurde nur in `collect_edges` gebraucht, um vor `cargo clean`/`cargo check -p "$PACKAGE"` in den Workspace zu wechseln. Cargo findet den Workspace aber selbst, egal aus welchem Unterverzeichnis man es startet. Deshalb wechselt das Skript jetzt einfach nach `$SOURCE_DIR`.

**Was sich geändert hat:**
- **Optionen:** `--rag-dir` und `RAG_DIR` gibt es nicht mehr. Der Standardwert von `--source-dir` ist jetzt direkt `$WORKBENCH_DIR/rag/resident/src/resident`, statt aus `<rag-dir>/src/resident` zusammengesetzt zu werden.
- **Neue Voraussetzung:** Das Quellverzeichnis muss im Cargo-Workspace des Pakets aus `--package` liegen. Das steht jetzt auch in der Hilfe. Zusätzlich bricht `resolve_paths` mit einer klaren Meldung ab, wenn das Verzeichnis fehlt.
- **Umbenennungen nach dem gleichen Prinzip:** Auch diese Namen bezogen sich auf das Beispielprojekt und folgen jetzt dem schon vorhandenen `RUSTIR_*`-Schema:

  | Vorher | Nachher |
  |---|---|
  | `RAG_PACKAGE` | `RUSTIR_PACKAGE` |
  | `RAG_TOOLCHAIN` | `RUSTIR_TOOLCHAIN` |
  | `RAG_CARGO_ARGS` | `RUSTIR_CARGO_ARGS` |
  | `$OUT_DIR/rag-target` | `$OUT_DIR/workspace-target` |

**Was du wissen solltest:**
- **Nicht rückwärtskompatibel:** Wer noch `--rag-dir` oder die alten `RAG_*`-Variablen benutzt, muss umstellen. `--rag-dir` führt jetzt zu „unknown argument“, die alten Variablen werden stillschweigend ignoriert.
- **Erster Lauf dauert länger:** Wegen des neuen Ordnernamens `workspace-target` baut der erste Lauf komplett neu. Den alten Ordner `rag-target` kannst du löschen.
- **Andere Verweise nicht geprüft:** Die Textsuche hat nicht funktioniert, also habe ich nicht geprüft, ob README oder andere Skripte die alten Namen noch verwenden.

Die übrigen Standardwerte (`xy-ai-resident`, Präfix `resident`, `testrag`) beziehen sich weiterhin auf das Beispielprojekt. Ich habe sie bewusst gelassen, weil sie das Projekt festlegen, das standardmäßig verwendet wird.
