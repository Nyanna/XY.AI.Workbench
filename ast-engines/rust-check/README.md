# rust-check

Check project-specific Rust architecture rules against source files with Tree-sitter. The checker does not run Cargo on the inspected project, resolve its dependencies, expand macros, or type-check code.

From this directory:

```sh
cargo run --target-dir .bin -- /path/to/project
cargo test --target-dir .bin
```

## Defaults and overrides

All rules are enabled by default, even without `rust-check.toml`. Use `disabled_rules` to opt out by diagnostic name; unknown names are configuration errors. Rules that require a project-specific pattern or type list only enforce it when provided.

- `excluded_paths` lists project-relative files or directories to skip when collecting Rust sources. An excluded directory is skipped recursively.
- Source roots default to `src`. Set `source_roots` for other layouts or multiple crate source trees. Source roots are relative to the project; `entry_file` and exception paths are relative to each source root.
- `cfg_test_directory` defaults to `test`. Below it, test cfg attributes are forbidden. Outside it, any file with a `#[cfg(test)]` must have exactly one, in the final `#[cfg(test)]`, `#[path = "test/<file>.rs"]`, `mod tests;` block, using the configured directory name. A matching test file does not require a footer, and the checker does not require the footer's target to exist.
- `production-test-attribute` forbids direct `#[test]` attributes outside the configured test directories.
- `test_directories` defaults to `test` and `tests`. These directories and the configured module test directory are exempt from production-only file name, non-leaf, public API, and layer-direction rules. The default forbidden file stems are `mod` and `helpers`. Non-leaf modules are `mod.rs` files and files with a sibling directory of the same stem.
- Top-level `test`, `tests`, and configured test directories are also checked, even outside the source roots. The checker applies file rules there without inferring layers for those directories.
- `compile-time-assertion` flags anonymous constants, assertions in constant expressions, and `static_assertions` macros unless they are inside a function body in a file under `test/` or `tests/`. Imports from `static_assertions` are allowed only under those directories.
- `test-logging` flags common logging and console-output macros and `tracing-test` log capture in test directories. Assert on values or state instead. This is a source-level check; it does not resolve custom logging wrappers or analyze subprocess output.
- `target-arch` allows only `x86_64` as a `target_arch` value in `cfg`, `cfg_attr`, and `cfg!` predicates. Other kinds of predicates are unaffected.
- `import-header` requires `use` and `extern crate` declarations at the top level, before implementation items. External module declarations may share the header with imports and re-exports.
- `qualified-path` requires importable paths in code to use a header import. For example, use `Cpu` with `use crate::queues::QueueKind::Cpu;`, and import `std::path::Path` to write `Path::new(...)`. Associated items such as `Path::new`, `u8::MAX`, and `<T as Trait>::Item` cannot themselves be imported. The rule uses source-level naming and syntax to recognize module paths and enum variants; it does not resolve dependencies, inspect macro arguments or attributes, or check inside inline modules, which have a separate import scope.
- `no_alias_chains` defaults to `true`: an import alias cannot use another explicit alias from the same file. Optional root and segment patterns filter expanded `use` paths.
- `forbid_public_raw_pointers` defaults to `true`. Public API checks inspect unrestricted `pub` function signatures, not function bodies. These are source-level checks, not a reconstruction of crate exports.
- Layers are inferred separately for each source root. If any top-level directory is named with one lowercase ASCII letter, the order is `a` through `z`. Existing layer directories must form a non-empty prefix: `a`, `b`, `c` is valid; `a`, `c` is not. Use `layers.ordered` for a different naming scheme or order. The entry file must declare every existing layer as an external module. It defaults to `lib.rs`, or `main.rs` if only the latter exists. Use `layers.entry_file` to override it. Layer direction checks explicit `crate`, `self`, and `super` paths, including grouped imports and re-exports.

Example `rust-check.toml`:

```toml
excluded_paths = ["src/generated"]
disabled_rules = ["non-leaf"]
forbidden_import_root = '^_[a-zA-Z0-9]+$'
forbidden_import_segment = '^l[0-9]{3}$'
forbidden_public_types = ["InternalTensor"]
public_api_exceptions = ["interop.rs"]

[layers]
ordered = ["core", "domain", "application"]
```

Diagnostics go to stderr with path, line and rule name. Exit status: `0` clean, `1` findings, `2` configuration, usage, or I/O error. Tests and other Rust callers can use `rust_check::check_project` to inspect structured diagnostics directly.

## AST edits

The AST editor uses `rust_check::check_file_candidate` before writing. The nearest ancestor `rust-check.toml` enables the check and defines the project root. With no configuration file, edits are not architecture-checked. The checker applies file rules to the rendered candidate at its intended path; it does not read other Rust sources or run project-wide rules.

## Adding a rule

1. Add one file in `src/rules/` and implement the shared `Rule` trait from `src/rule.rs`.
2. Declare the module in `src/rules.rs` and register the rule under its diagnostic name in `src/registry.rs`.
3. Add a regression test that asserts structured diagnostics. Put module-local tests in `test/<module>.rs` next to the source file and include them with the test module footer described above.

Rules can validate configuration, inspect a source root and its file list, or inspect a parsed file. The engine parses each file once and only calls the invalid-file hook for malformed sources. Cargo builds into `.bin` by default.
