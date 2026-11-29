Control Request:
```yaml
id: 7b61-83-0
toolName: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render-resident.sh
  reason: Read the render script directly to see the check command
```
/answer 7b61-83-0 allow
Control Request:
```yaml
id: 7b61-84-83
result:
  structuredContent:
    read:
      results:
      - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/scripts/render-resident.sh
        nodes:
        - id: wsOXc0|h9tL3l
          excert: "#!/usr/bin/env bash"
        - id: set
          excert: set -euo pipefail
        - id: SCRIPT_DIR
          excert: "SCRIPT_DIR=\"$(cd \"$(dirname \"${BASH_SOURCE[0]}\")\" && pwd)\""
        - id: RUSTIR_DIR
          excert: RUSTIR_DIR="$(dirname "$SCRIPT_DIR")"
        - id: WORKBENCH_DIR
          excert: WORKBENCH_DIR="$(cd "$RUSTIR_DIR/../.." && pwd)"
        - id: DRIVER_DIR
          excert: DRIVER_DIR="$WORKBENCH_DIR/ast-engines/rustir-driver"
        - id: RAG_DIR
          excert: "RAG_DIR=\"${RAG_DIR:-$WORKBENCH_DIR/rag}\""
        - id: SOURCE_DIR
          excert: "SOURCE_DIR=\"${SOURCE_DIR:-$RAG_DIR/src/resident}\""