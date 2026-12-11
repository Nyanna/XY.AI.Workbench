Korrigiere folgende Fehler.
Hinweis: generische namen wie `mod` sind nicht erlaubt. Es sollte ein semantisch zutreffender Name gewählt werden.

Architecture check failed; Resident tests were not run.
src/core/mod.rs:1: file-name: forbidden file stem `mod`
src/layers/mod.rs:1: file-name: forbidden file stem `mod`
src/layers/trigram/mod.rs:1: file-name: forbidden file stem `mod`
src/layers/trigram/test/trie.rs:114: import-header: declare imports in the file header
Full details: /tmp/cargo-test-pqOTq3/architecture.tx

[include](/home/user/xyan/xy.ai.workbench/rag/base/project/index.md)


Result Stats: id=1881105468, total: 3075, in: 2868, out: 207, total: 0
Tool:
```yaml
id: call_56796316ceec46f0ac72f234a07338fc
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/rag/base/src/core/mod.rs
  - /home/user/xyan/xy.ai.workbench/rag/base/src/layers/mod.rs
  - /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/mod.rs
  - /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/test/trie.rs
  - /home/user/xyan/xy.ai.workbench/rag/base/src/lib.rs
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/base/src
    pattern: mod (core|layers|trigram)\b|mod\.rs
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.*'
    dir_exclude_mask:
    - .bin
    - target
  reason: Moduldeklarationen und den beanstandeten Testimport finden.
```
/call call_56796316ceec46f0ac72f234a07338fc
ToolResult:
```yaml
id: call_56796316ceec46f0ac72f234a07338fc
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/base/src
      matches:
      - path: lib.rs
        matches:
        - pub mod core;
        - pub mod layers;
      - path: layers/mod.rs
        matches:
        - pub mod trigram;
  outline:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/core/mod.rs
      nodes:
      - id: ModuleDoc
        excert: "//! Core building blocks of the RAG engine: query, result set, layer"
      - id: a4I91V|FiyL6K
        excert: pub mod engine;
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/mod.rs
      nodes:
      - id: ModuleDoc
        excert: "//! Concrete layer implementations (grep, BM25, AST, cache, ...)."
      - id: rNK3Tx|U9efiW
        excert: pub mod dir_cache;
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/mod.rs
      nodes:
      - id: ModuleDoc
        excert: "//! Trigram layer: text-pattern search gated by a per-file trigram signature."
      - id: fjEeTt|7ZExpl
        excert: pub mod index;
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/test/trie.rs
      nodes:
      - id: IEShEU|s1yDVN
        excert: use super::*;
      - id: test_vector_bytes_and_mask
        excert: "fn test_vector_bytes_and_mask() {"
      - id: container_roundtrip
        excert: "fn container_roundtrip() {"
      - id: order_and_dup_invariance
        excert: "fn order_and_dup_invariance() {"
      - id: edge_cases
        excert: "fn edge_cases() {"
      - id: full_set
        excert: "fn full_set() {"
      - id: key_out_of_range
        excert: "fn key_out_of_range() {"
      - id: invalid_params
        excert: "fn invalid_params() {"
      - id: corrupt_inputs_never_panic
        excert: "fn corrupt_inputs_never_panic() {"
      - id: bad_magic_and_version
        excert: "fn bad_magic_and_version() {"
      - id: query_matching_basic
        excert: "fn query_matching_basic() {"
      - id: corrected_threshold_for_collisions
        excert: "fn corrected_threshold_for_collisions() {"
      - id: 19rSLK|9lXsCN
        excert: use proptest::prelude::*;
      - id: bVhTxD|iTINQi
        excert: "proptest! {"
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/lib.rs
      nodes:
      - id: ModuleDoc
        excert: //! xy.ai.rag - Layered Anytime Retrieval Engine.
      - id: M4okmj|U80sR5
        excert: pub mod core;
      - id: xLpY3U|tx8ZzX
        excert: "pub const VERSION: &str = env!(\"CARGO_PKG_VERSION\");"
```
Result Stats: id=1905222494, total: 4028, in: 3769, out: 259, total: 0
Tool:
```yaml
id: call_b95f361c416e47419ec1ee4ca102c018
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/rag/base/src/core/mod.rs
    ids:
    - a4I91V|FiyL6K
  - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/mod.rs
    ids:
    - rNK3Tx|U9efiW
  - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/mod.rs
    ids:
    - fjEeTt|7ZExpl
  - path: /home/user/xyan/xy.ai.workbench/rag/base/src/lib.rs
    ids:
    - M4okmj|U80sR5
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/rag/base/tests
    pattern: "file-name|import-header|mod\\.rs|#\\[path"
    file_include_mask:
    - '*.rs'
    - '*.toml'
    - '*.sh'
    file_exclude_mask:
    - '*.min.*'
    dir_exclude_mask:
    - .bin
    - target
  reason: "Untermodulstruktur und Namensregeln prüfen, damit die öffentlichen Modulpfade stabil bleiben."
```
/call call_b95f361c416e47419ec1ee4ca102c018
ToolResult:
```yaml
id: call_b95f361c416e47419ec1ee4ca102c018
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/rag/base/tests
  read:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/core/mod.rs
      nodes:
      - id: a4I91V|FiyL6K
        type: ImportGroup
        code: |
          pub mod engine;
          pub mod executor;
          pub mod layer;
          pub mod persistence;
          pub mod query;
          pub mod registry;
          pub mod result;
          pub mod topology;
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/mod.rs
      nodes:
      - id: rNK3Tx|U9efiW
        type: ImportGroup
        code: |
          pub mod dir_cache;
          pub mod glob_layer;
          pub mod grep_layer;
          pub mod merge_layer;
          pub mod trigram;
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/mod.rs
      nodes:
      - id: fjEeTt|7ZExpl
        type: ImportGroup
        code: |
          pub mod index;
          pub mod layer;
          pub mod normalize;
          pub mod signature;
          pub mod trie;
          pub mod vocab;
          pub use layer::TrigramLayer;
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/lib.rs
      nodes:
      - id: M4okmj|U80sR5
        type: ImportGroup
        code: |
          pub mod core;
          pub mod layers;
```
Result Stats: id=1304295567, total: 4640, in: 4382, out: 258, total: 0
Tool:
```yaml
id: call_81d3d498efb046f8b77e86112ec09e0c
tool: ast_edit
arguments:
  move:
  - path: /home/user/xyan/xy.ai.workbench/rag/base/src/core/mod.rs
    target: /home/user/xyan/xy.ai.workbench/rag/base/src/core.rs
  - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/mod.rs
    target: /home/user/xyan/xy.ai.workbench/rag/base/src/layers.rs
  - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/mod.rs
    target: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram.rs
  - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/test/trie.rs
    target: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/test/trie.rs
    ids:
    - 19rSLK|9lXsCN
    targetId: IEShEU|s1yDVN
    position: after
  reason: Die Moduldateien nach ihren Modulen benennen und den Proptest-Import in den Dateikopf verschieben.
```
/call call_81d3d498efb046f8b77e86112ec09e0c
ToolResult:
```yaml
id: call_81d3d498efb046f8b77e86112ec09e0c
result:
  move:
    results:
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/core/mod.rs
      target: /home/user/xyan/xy.ai.workbench/rag/base/src/core.rs
      moved:
      - old: ModuleDoc
        new: ModuleDoc
      - old: a4I91V|FiyL6K
        new: a4I91V|FiyL6K
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/mod.rs
      target: /home/user/xyan/xy.ai.workbench/rag/base/src/layers.rs
      moved:
      - old: ModuleDoc
        new: ModuleDoc
      - old: rNK3Tx|U9efiW
        new: rNK3Tx|U9efiW
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/mod.rs
      target: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram.rs
      moved:
      - old: ModuleDoc
        new: ModuleDoc
      - old: fjEeTt|7ZExpl
        new: fjEeTt|7ZExpl
    - path: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/test/trie.rs
      target: /home/user/xyan/xy.ai.workbench/rag/base/src/layers/trigram/test/trie.rs
      moved:
      - old: 19rSLK|9lXsCN
```
Result Stats: id=412074053, total: 5038, in: 2294, out: 56, read: 2688, total: 0
Tool:
```yaml
id: call_ab8d16cbb78f4632ba06cba172c52c4f
tool: run_command
arguments:
  items:
  - cwd: /home/user/xyan/xy.ai.workbench/rag/base
    id: runTests
  reason: Architekturprüfung und Cargo-Tests nach den Änderungen ausführen.
```
/call call_ab8d16cbb78f4632ba06cba172c52c4f
ToolResult:
```yaml
id: call_ab8d16cbb78f4632ba06cba172c52c4f
result:
  results:
  - index: 0
    stdout: |
      OK: 37 tests passed
```
Result Stats: id=1857052434, total: 5152, in: 845, out: 83, read: 4224, total: 0
Die drei `mod.rs`-Dateien heißen jetzt `src/core.rs`, `src/layers.rs` und `src/layers/trigram.rs`. Die öffentlichen Modulpfade bleiben unverändert.

Der `proptest`-Import in `src/layers/trigram/test/trie.rs` steht jetzt im Dateikopf.

Die Architekturprüfung ist bestanden; alle 37 Tests waren erfolgreich.