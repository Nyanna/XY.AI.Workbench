# rustir

Rust library and CLI that decomposes a Rust codebase into an intermediate representation (IR) of independent objects and renders it back as a crate with a topological directory layout.

## Pipeline

```
source crate --parser--> Project (IR) --transform--> Project --emit--> rendered crate
```

The IR holds no original source files or original module structure. Everything the renderer needs is derived from the objects and their dependencies.

## CLI

- `parse`: parse a project and report on its IR. Takes an optional edges file.
- `render`: parse and write a crate to an output directory. Takes an optional edges file and a sources-only mode that replaces generated sources without rewriting `Cargo.toml`.
- `render --fold-below <lines>`: objects shorter than this with exactly one user are merged into that user (default 10, `0` disables merging). Methods and impl blocks are never merged.
- Exact flags are defined in `src/cli/args.rs`.

`render` writes `test-only-objects.txt` in the output directory. It lists IR objects reached only through test code, one per line, grouped and sorted by their generated source paths. Names are sorted within each file, and objects without a generated file are listed last. Test-only reachability is computed before module folding; the sort uses the final layout. It excludes test objects themselves, unreferenced objects, and objects also reachable from non-test code, including the binary entry point and non-test root exports. The report is overwritten on every successful render, including in sources-only mode, and is empty when there are no matches.

Cargo targets under `src/bin/` are separate consumers, not IR objects. A full render does not copy them. Sources-only rendering replaces the target's `src/bin/` with an unchanged copy from the input crate, or removes it if the input has none. For an in-place render, `src/bin/` stays in place. The existing target manifest must use the library name expected by the copied binaries. The `src/main.rs` entry point retains its existing handling.

The output directory must be empty or previously generated. A foreign non-empty directory is refused.

## IR model (`src/ir/model.rs`)

- `Project`: `root`, `modules`, `objects: ObjectTable`, `qualifiers`, `gates`, `aliases`, `module_aliases`, `manifest`.
- `Object`: `name`, `kind`, `body` (source text), `dependencies` (names or external paths).
- `ObjectKind`: Struct, Enum, Union, Trait, TypeAlias, Function, Const, Static, Macro.
- `gates`: object name to `cfg` predicate.
- Object names are unique project-wide. `parse_project` rejects duplicates.
- Name collisions come only from internal names versus external imports.

## Source layout

| Path | Role |
| --- | --- |
| `src/parser/` | Files, manifest, collection of objects, dependencies, gates, edges, project assembly |
| `src/ir/` | Model, object table, dependents graph, conflicts, topology, test grouping |
| `src/ir/topology.rs` | SCCs, dominators, layer numbers; `arrange` returns a `Scope` of layers and `Node`s |
| `src/ir/hosting.rs` | Detects test objects and groups them. Returns `Hosting { groups, edges }` |
| `src/transform/` | `Transform` trait and `apply_all` pipeline over `Project` |
| `src/emit/layout.rs` | Assigns every object a module path and decides test hosts |
| `src/emit/module.rs` | Renders one object as a module file and the test declarations |
| `src/emit/paths.rs`, `imports.rs`, `visibility.rs`, `edits.rs` | Path rewriting, `use` blocks, visibility edits, text edits |
| `src/emit/declare.rs`, `root.rs`, `tree.rs`, `writer.rs` | `mod` declarations, `lib.rs`/`main.rs`/`Cargo.toml`, directory writing |
| `src/cli/` | Argument parsing, dispatch, report |
| `tests/arch.rs` | Renders a demo project and checks the output architecture |
| `tests/hygiene.rs` | Checks rustir's own sources against the project rules |

## Rendered layout

- Every object is its own leaf module with its own namespace and its own `use` header.
- Each directory has layers `a`..`z` (two letters beyond 26). Dependencies sit in lower layers, users in higher ones.
- Layer names and reserved words are never used as module names. Colliding names get a kind suffix.
- Dependencies used exclusively by one object live in a subdirectory of that object.
- Mutually dependent objects (SCC) share a directory.
- Non-leaf files (`mod.rs`, `lib.rs`) contain only module declarations and re-exports.
- Macros are not imported by path. Their modules carry `#[macro_use]` and are declared before their users.
- Dependencies never point upwards. Imports use direct `crate::` paths without alias chains.
- Visibility is derived only from the dependency edges. An object (or inherent member) with an incoming edge is `pub(crate)`, one without is private, and `main` is `pub`. Visibility written in the original source is replaced, never kept.
- Fields follow their type: private for a private type, `pub(crate)` otherwise.

## Test hosting

Test objects are detected by a `#[test]` attribute or a gate requiring `test`. Objects used by non-test code are never tests.

- Every test is its own module in its own file and never shares a namespace with other tests.
- Tests are connected only through real use of another test (helper). Such tests form one group.
- No artificial edges are added to the topology.
- Tests never sit on a regular layer. Every group is hosted by exactly one non-macro leaf module, chosen after the topology is known: the first one at or after the last used module in declaration order. That way no dependency points upwards and macros stay visible.
- Test files live under the host's `test` directory:

```
<level>/<host>.rs                  ends with: #[cfg(test)] #[path = "test/<host>.rs"] mod tests;
<level>/test/<host>.rs             only `#[path = "<host>/<test>.rs"] pub(crate) mod <test>;`
<level>/test/<host>/<test>.rs      the test object with its own imports
```

- Test module path: `<host module>::tests::<test>`. Extra `cfg` gates beyond `test` stay on the declaration.

## Rules for this repository

- Documentation and code comments are in English. Keep comments minimal and free of plan references.
- Direct child modules live in subdirectories.
- Dependencies must not point upwards.
- Non-leaf modules contain only module declarations and re-exports.
- Tests never verify contracts through logging.
- `use` paths are direct, without needless alias chains.
- Tests of a module live in `<level>/test/<name>.rs`. The source file ends with:

```rust
#[cfg(test)]
#[path = "test/<name>.rs"]
mod tests;
```

## Working notes

- Run `cargo test` for unit tests, `tests/arch.rs` and `tests/hygiene.rs`.
- Rendering a large project (for example `testrag`) and running its tests is the end-to-end check.
- A test group without any internal dependency is still hosted. It falls back to the first non-macro module.
- If a project has no non-macro, non-test object, its tests are not rendered.
