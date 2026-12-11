# rust-check

Check project-specific Rust architecture rules against source files with Tree-sitter. The checker does not run Cargo on the inspected project, resolve its dependencies, expand macros, or type-check code.

From this directory:

```
cargo run --target-dir .bin -- /path/to/project
cargo test --target-dir .bin
```

Rules are opt-in through `rust-check.toml` in the project directory. Without a config, the checker parses Rust files under `src/`. Specify `source_roots` for other layouts or multiple crate source trees. Source roots are relative to the project; `entry_file` and exception paths are relative to each source root.

```
source_roots = ["src"]
test_directories = ["test", "tests"]
cfg_test_directory = "test"
forbidden_file_stems = ["mod", "helpers"]
declarations_only_in_non_leaf = true
no_compile_time_assertions = true
no_alias_chains = true
forbidden_import_root = '^_[a-zA-Z0-9]+$'
forbidden_import_segment = '^l[0-9]{3}$'
forbidden_public_types = ["InternalTensor"]
forbid_public_raw_pointers = true
public_api_exceptions = ["interop.rs"]

[layers]
ordered = ["core", "domain", "application"]
contiguous_directories = true
entry_file = "lib.rs"
```

- `cfg_test_directory` prohibits `#[cfg(test)]` and `#![cfg(test)]` anywhere below a directory with that name. Outside it, any file with a test cfg or matching test file must have exactly one test cfg, in the final `#[cfg(test)]`, `#[path = "test/<file>.rs"]`, `mod tests;` block. The path uses the configured directory name and must identify an existing file.
- `test_directories` identifies paths exempt from production-only file name, non-leaf, compile-time assertion, public API, and layer-direction rules. Non-leaf modules are `mod.rs` files and files with a sibling directory of the same stem.
- `no_alias_chains` rejects defining an import alias through another explicit alias from the same file. Root and segment patterns filter expanded `use` paths.
- Public API checks inspect unrestricted `pub` function signatures, not function bodies. These are source-level checks, not a reconstruction of crate exports.
- Layer direction follows the configured order. It inspects explicit `crate`, `self`, and `super` paths, including grouped imports and re-exports, using conventional module file paths. The optional directory rule requires existing layer directories to be a non-empty prefix of the list. An optional `entry_file` requires an external module declaration for each existing layer directory.

Diagnostics go to stderr with path, line and rule name. Exit status: `0` clean, `1` findings, `2` configuration, usage, or I/O error. Tests and other Rust callers can use `rust_check::check_project` to inspect structured diagnostics directly.

## Adding a rule

1. Add one file in `src/rules/` and implement the shared `Rule` trait from `src/rule.rs`.
2. Declare the module in `src/rules.rs` and add its rule to `src/registry.rs`. Static registration does not require changes to the engine.
3. Add a regression test that asserts structured diagnostics. Put module-local tests in `test/<module>.rs` next to the source file and include them with the test module footer described above.

Rules can validate configuration, inspect a source root and its file list, or inspect a parsed file. The engine parses each file once and only calls the invalid-file hook for malformed sources. Cargo builds into `.bin` by default.
