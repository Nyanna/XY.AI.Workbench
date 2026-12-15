Prüfe, ob die gerenderten use Deklarationen sortiert sind oder zufällig ausgegeben werden.
[include](/home/user/xyan/xy.ai.workbench/ast-engines/rustir/project/index.md)
Result Stats: id=27714049, total: 4643, in: 4371, out: 272, total: 0
Tool:
```yaml
id: call_7042b312689b4b74992ec6df4fbbad3f
tool: ast_retrieve
arguments:
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit
    pattern: "BTreeSet|HashSet|sort(_unstable)?|pub use |use \\{"
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - target
    - node_modules
    limit: 50
  - directory:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/tests
    pattern: imports|pub use |use crate::|sort
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - target
    - node_modules
    limit: 25
  outline:
  - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/imports.rs
  - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/module.rs
  - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/root.rs
  reason: Ich suche die Renderpfade für `use` und `pub use` sowie vorhandene Tests zur Ausgabereihenfolge.
```
/call call_7042b312689b4b74992ec6df4fbbad3f
ToolResult:
```yaml
id: call_7042b312689b4b74992ec6df4fbbad3f
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit
      matches:
      - path: assemble.rs
        matches:
        - "use std::collections::{BTreeMap, BTreeSet};"
        - "dropped: BTreeSet<String>,"
        - "let resolved: BTreeSet<String> = object"
        - "dropped: BTreeSet::new(),"
        - "let own: BTreeSet<&str> = members"
      - path: edits.rs
        matches:
        - "edits.sort_by(|a, b| b.start.cmp(&a.start));"
      - path: fold.rs
        matches:
        - "use std::collections::{BTreeMap, BTreeSet};"
        - "let tests: BTreeSet<String> = host_tests(table, &project.gates, &roots)"
        - "let targets: BTreeSet<&str> = project"
        - "fn imported<'a>(table: &ObjectTable, object: &'a Object) -> BTreeSet<&'a str> {"
        - "fn claimed<'a>(table: &ObjectTable, object: &'a Object) -> BTreeSet<&'a str> {"
        - combined.dependencies.sort();
      - path: imports.rs
        matches:
        - use std::collections::BTreeSet;
        - ") -> (String, BTreeSet<&'a str>) {"
        - ") -> (Vec<String>, BTreeSet<&'a str>) {"
        - "let internal: BTreeSet<&str> = object"
        - "let aliased: BTreeSet<String> = project"
        - "let external: BTreeSet<_> = object"
        - ".map(|path| (format!(\"use {path};\"), local_name(path)))"
        - let mut external_bindings = BTreeSet::new();
      - path: layout.rs
        matches:
        - "use std::collections::{BTreeMap, BTreeSet};"
        - "macros: BTreeSet<String>,"
        - "used: BTreeSet<String>,"
        - "root_names: BTreeSet<String>,"
        - "hosted: BTreeSet<String>,"
        - "fn host_module(&self, uses: &BTreeSet<String>, order: &[String]) -> Option<String> {"
        - "crowded: &BTreeSet<String>,"
        - "fn crowded_stems(table: &ObjectTable) -> BTreeSet<String> {"
        - let mut seen = BTreeSet::new();
        - let mut crowded = BTreeSet::new();
      - path: module.rs
        notice: 1 additional matches hidden
        matches:
        - "use std::collections::{BTreeMap, BTreeSet};"
        - "incoming: &BTreeMap<String, BTreeSet<String>>,"
        - "external_bindings: &BTreeSet<&str>,"
        - let no_aliases = BTreeSet::new();
      - path: paths.rs
        notice: 1 additional matches hidden
        matches:
        - use std::collections::BTreeSet;
        - "qualifiers: &'a BTreeSet<String>,"
        - "module_aliases: &'a BTreeSet<String>,"
        - "external_bindings: &'a BTreeSet<&'a str>,"
        - "qualifiers: &BTreeSet<String>,"
        - "module_aliases: &BTreeSet<String>,"
      - path: root.rs
        notice: 1 additional matches hidden
        matches:
        - "text.push_str(&format!(\"pub use crate::{module}::{target};\\n\"));"
        - "&format!(\"pub use crate::{module}::{target} as {};\\n\", export.name),"
      - path: tree.rs
        matches:
        - entries.sort_unstable();
      - path: test/imports.rs
        matches:
        - "fn external_imports_follow_the_internal_ones_sorted() {"
      - path: test/module.rs
        notice: 1 additional matches hidden
        matches:
        - "\"fn check() {{ use {local}::Receiver; {local}::channel(); crate::{local}::channel(1, 2); }}\""
        - "assert!(rendered.text.contains(& format!(\"use {import};\")));"
        - "assert!(rendered.text.contains(& format!(\"use {local}::Receiver;\")));"
      - path: test/paths.rs
        notice: 1 additional matches hidden
        matches:
        - "let qualifiers: BTreeSet<String> = [\"ir\", \"cli\", \"report\", \"demo\"]"
        - "let aliases: BTreeSet<String> = aliases.iter().map(|a| a.to_string()).collect();"
      - path: test/root.rs
        notice: 1 additional matches hidden
        matches:
        - "\"#![allow(unused_imports)]\\n\\npub(crate) mod a;\\n\\npub use crate::a::alpha::Alpha as Alias;\\npub use crate::a::alpha::Alpha;\\n\""
      warnings:
      - "Limit of 50 matches reached (total 56); narrow pattern, directory or the file/dir masks."
    - directory:
      - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/tests
      matches:
      - path: arch.rs
        matches:
        - "\"#[macro_use]\\nmod macros;\\nmod base;\\nmod helper;\\nmod mid;\\nmod top;\\npub use crate::top::top;\\n\","
        - "\"use crate::base::base;\\n\\npub fn mid() -> u32 {\\n    base() + 1\\n}\\n\\n#[cfg(test)]\\nmod tests {\\n    use super::*;\\n\\n    #[test]\\n    fn mid_adds_one() {\\n        assert_eq!(mid(), 2);\\n    }\\n}\\n\","
        - "\"use crate::base::base;\\nuse crate::helper::helper;\\nuse crate::mid::mid;\\n\\npub fn top() -> u32 {\\n    mid() + helper() + base()\\n}\\n\\n#[cfg(test)]\\nmod tests {\\n    use super::*;\\n\\n    #[test]\\n    fn top_sums_all_parts() {\\n        assert_eq!(top(), 13);\\n    }\\n}\\n\","
        - files.sort();
        - "fn crate_imports(text: &str) -> Vec<Vec<String>> {"
        - .filter_map(|line| line.strip_prefix("use crate::"))
        - expected.sort_unstable();
        - found.sort_unstable();
        - layers.sort();
        - "let declaration = [\"mod \", \"pub mod \", \"pub(crate) mod \", \"use \", \"pub use \"]"
        - "for target in crate_imports(&read_to_string(file).unwrap()) {"
        - "assert!(is_below(& target, & own), \"{}: imports {target:?}\", file.display());"
        - "\"#[cfg(target_os = \\\"linux\\\")]\\nmod platform;\\n\\n#[cfg(unix)]\\npub use crate::platform::run;\\n\","
        - ".contains(\"#[cfg(all(target_os = \\\"linux\\\", unix))]\\npub use \"))"
      - path: cli.rs
        matches:
        - let adapter = "use crate::a::DType;
      - path: hygiene.rs
        matches:
        - files.sort();
        - '|| line.starts_with("use ") || line.starts_with("pub use "))'
        - "let collision_imports = ["
        - let is_use = line.starts_with("use ") || line.starts_with("pub use ");
        - "collision_imports.iter().any(|& (file, import) | relative =="
      - path: render.rs
        matches:
        - "\"mod model;\\nmod shapes;\\nmod util;\\n#[macro_use]\\nmod macros;\\npub use model::Shape;\\npub use shapes::{describe, Kind};\\n\","
        - "\"use std::collections::BTreeMap;\\nuse std::fmt;\\n\\nuse crate::util::clamp;\\n\\npub struct Shape {\\n    name: String,\\n    sides: u32,\\n    tags: BTreeM…Display for Shape {\\n    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {\\n        write!(f, \\\"{}:{}\\\", self.name, self.sides)\\n    }\\n}\\n\","
        - "\"use crate::model::Shape;\\nuse crate::util::clamp;\\n\\n#[derive(Debug, Clone, Copy, PartialEq, Eq)]\\npub enum Kind {\\n    Triangle,\\n    Square,\\n}\\n\\n…l())\\n}\\n\\npub(super) fn corners(kind: Kind) -> u32 {\\n    match kind {\\n        Kind::Triangle => clamp(3),\\n        Kind::Square => 4,\\n    }\\n}\\n\","
        - "\"mod inner; pub use crate::inner::{Value as a, Value as PublicValue}; #[cfg(any())] pub fn unavailable() {} pub fn direct() -> u32 { 3 }\","
      warnings:
      - 2 match line(s) exceeded 300 characters and were shortened in the middle.
  outline:
    results:
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/imports.rs
      nodes:
      - id: 1jc9K7|q6I2O3
        excert: use std::collections::BTreeSet;
      - id: gate_attribute
        excert: "pub fn gate_attribute(gate: Option<&str>) -> String {"
      - id: local_name
        excert: "pub fn local_name(path: &str) -> Option<&str> {"
      - id: mentions
        excert: "fn mentions(body: &str, name: &str) -> bool {"
      - id: is_member
        excert: "fn is_member(project: &Project, name: &str) -> bool {"
      - id: use_block
        excert: "pub fn use_block<'a>(     project: &Project,     layout: &Layout,     object: &…"
      - id: use_lines
        excert: "fn use_lines<'a>(     project: &Project,     layout: &Layout,     object: &'a O…"
      - id: owhST7|p7XwUD
        excert: "#[cfg(test)]"
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/module.rs
      nodes:
      - id: lkS59I|a2ZQ5i
        excert: "use std::collections::{BTreeMap, BTreeSet};"
      - id: ModuleSource
        excert: "pub struct ModuleSource {"
      - id: Rewritten
        excert: "struct Rewritten {"
      - id: exposure_of
        excert: "fn exposure_of(     incoming: &BTreeMap<String, BTreeSet<String>>,     object: …"
      - id: rewrite
        excert: "fn rewrite(     project: &Project,     layout: &Layout,     object: &Object,   …"
      - id: leaf_name
        excert: "fn leaf_name(module: &str) -> &str {"
      - id: test_block
        excert: "fn test_block(module: &str) -> String {"
      - id: module_source
        excert: "pub fn module_source(     project: &Project,     layout: &Layout,     incoming:…"
      - id: test_declarations
        excert: "pub fn test_declarations(     project: &Project,     layout: &Layout,     modul…"
      - id: UlxSs4|ZBTFZD
        excert: "#[cfg(test)]"
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/root.rs
      nodes:
      - id: dN8G38|hQ2zzI
        excert: use crate::emit::imports::gate_attribute;
      - id: xSosl9|jXW8Dg
        excert: "pub const GENERATED_MARK: &str = \"# generated by rustir\";"
      - id: Declared
        excert: "pub struct Declared {"
      - id: package_name
        excert: "pub fn package_name(project: &Project) -> String {"
      - id: invalid_export
        excert: "pub fn invalid_export(export: &RootExport) -> RustirError {"
      - id: lib_source
        excert: "pub fn lib_source(     modules: &str,     project: &Project,     layout: &Layou…"
      - id: main_source
        excert: "pub fn main_source(package: &str, module: &str) -> String {"
      - id: cargo_source
        excert: "pub fn cargo_source(project: &Project, package: &str, binary: bool) -> String {"
      - id: d1AbVT|7v6zQo
        excert: "#[cfg(test)]"
```
Result Stats: id=182461838, total: 7609, in: 3004, out: 281, read: 4324, total: 0
Tool:
```yaml
id: call_38c5bcfaae014dbda4ee8bfc5ce8a899
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/imports.rs
    ids:
    - use_block
    - use_lines
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/module.rs
    ids:
    - module_source
    - rewrite
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/root.rs
    ids:
    - lib_source
    - main_source
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/test/imports.rs
    name: external_imports_follow_the_internal_ones_sorted
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src
    pattern: root\.exports|struct RootExport|root_exports|dependencies\.sort|Item::Use
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - target
    - node_modules
    limit: 40
  reason: "Ich prüfe die konkreten Sortierschlüssel, die Behandlung von Block-Imports und die Herkunft der Reihenfolge bei Re-Exports."
```
/call call_38c5bcfaae014dbda4ee8bfc5ce8a899
ToolResult:
```yaml
id: call_38c5bcfaae014dbda4ee8bfc5ce8a899
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src
      matches:
      - path: emit/fold.rs
        matches:
        - .root_exports
        - combined.dependencies.sort();
      - path: emit/module.rs
        matches:
        - "let mut edits = visibility_edits(&file, &source, exposure, &project.root_exports);"
      - path: emit/root.rs
        matches:
        - "if !project.root_exports.is_empty() {"
        - "for export in &project.root_exports {"
      - path: emit/tree.rs
        matches:
        - "for export in &project.root_exports {"
        - "let mut layout = if project.root_exports.is_empty() {"
        - "Layout::with_exports(&project.objects, &project.gates, &project.root_exports)"
      - path: emit/test/fold.rs
        matches:
        - .root_exports
      - path: emit/test/root.rs
        matches:
        - "project.root_exports = vec!["
        - "project.root_exports.push(export(\"Alias\", \"Missing\", None));"
        - "project.root_exports.push(export(\"Alpha\", \"Alpha\", Some(\"feature = \\\"api\\\"\")));"
      - path: emit/test/tree.rs
        matches:
        - .root_exports
      - path: ir/hosting.rs
        matches:
        - .root_exports
      - path: ir/model.rs
        matches:
        - "pub struct RootExport {"
        - "pub root_exports: Vec<RootExport>,"
        - "root_exports: Vec::new(),"
        - self.root_exports.iter().any(|export| export.target == name)
      - path: ir/table.rs
        matches:
        - object.dependencies.sort();
      - path: ir/test/hosting.rs
        matches:
        - "project.root_exports = vec!["
      - path: parser/facade.rs
        matches:
        - "pub fn root_exports(root: &Path, sources: &Sources) -> RustirResult<Vec<RootExport>> {"
      - path: parser/project.rs
        matches:
        - "use crate::parser::facade::{root_exports, Sources};"
        - "project.root_exports = root_exports(lib, &parsed)?;"
      - path: parser/test/facade.rs
        matches:
        - "root_exports(Path::new(\"src/lib.rs\"), &sources)"
      - path: parser/test/project.rs
        matches:
        - "assert_eq!(project.root_exports[0].target, \"main\");"
        - "assert_eq!(project.root_exports.len(), 1);"
        - "let export = &project.root_exports[0];"
  find:
    results:
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/test/imports.rs
      nodes:
      - id: external_imports_follow_the_internal_ones_sorted
        code: |
          #[test]
          fn external_imports_follow_the_internal_ones_sorted() {
              let project = project(
                  vec![
                      object("Alpha", ObjectKind::Struct, & ["Beta", "std::path::PathBuf",
                      "std::fmt"]), object("Beta", ObjectKind::Struct, & [])
                  ],
              );
              assert_eq!(
                  block(& project, "Alpha"),
                  "use crate::a::alpha::a::beta::Beta;\nuse std::fmt;\nuse std::path::PathBuf;\n\n"
              );
          }
  read:
    results:
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/imports.rs
      nodes:
      - id: use_block
        type: ItemFn
        code: |
          pub fn use_block<'a>(
              project: &Project,
              layout: &Layout,
              object: &'a Object,
          ) -> (String, BTreeSet<&'a str>) {
              let (lines, external_bindings) = use_lines(project, layout, object);
              if lines.is_empty() {
                  return (String::new(), external_bindings);
              }
              (format!("{}\n\n", lines.join("\n")), external_bindings)
          }
      - id: use_lines
        type: ItemFn
        code: |
          fn use_lines<'a>(
              project: &Project,
              layout: &Layout,
              object: &'a Object,
          ) -> (Vec<String>, BTreeSet<&'a str>) {
              let internal: BTreeSet<&str> = object
                  .dependencies
                  .iter()
                  .map(String::as_str)
                  .filter(|name| *name != object.name && project.objects.contains(name))
                  .filter(|name| !layout.is_macro(name) && !is_member(project, name))
                  .collect();
              let alias_only = |name: &str| {
                  project
                      .aliases
                      .get(&object.name)
                      .is_some_and(|aliases| aliases.values().any(|target| target == name))
                      && !mentions(&object.body, name)
              };
              let mut lines: Vec<String> = internal
                  .iter()
                  .filter(|name| !alias_only(name))
                  .filter_map(|name| {
                      layout
                          .module(name)
                          .map(|module| {
                              let gate = project.gates.get(*name).map(String::as_str);
                              format!("{}use crate::{module}::{name};", gate_attribute(gate))
                          })
                  })
                  .collect();
              let aliased: BTreeSet<String> = project
                  .aliases
                  .get(&object.name)
                  .into_iter()
                  .flatten()
                  .filter(|(alias, _)| !internal.contains(alias.as_str()))
                  .filter(|(_, target)| !layout.is_macro(target))
                  .filter_map(|(alias, target)| {
                      let module = layout.module(target)?;
                      let gate = project.gates.get(target).map(String::as_str);
                      Some(
                          format!(
                              "{}use crate::{module}::{target} as {alias};", gate_attribute(gate)
                          ),
                      )
                  })
                  .collect();
              lines.extend(aliased);
              let external: BTreeSet<_> = object
                  .dependencies
                  .iter()
                  .filter(|path| path.contains("::") && !path.starts_with("crate::"))
                  .filter(|path| !project.objects.contains(path))
                  .filter(|path| {
                      local_name(path)
                          .map_or(true, |local| local != object.name && !internal.contains(local))
                  })
                  .map(|path| (format!("use {path};"), local_name(path)))
                  .collect();
              let mut external_bindings = BTreeSet::new();
              for (line, binding) in external {
                  lines.push(line);
                  external_bindings.extend(binding);
              }
              (lines, external_bindings)
          }
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/module.rs
      nodes:
      - id: module_source
        type: ItemFn
        code: |
          pub fn module_source(
              project: &Project,
              layout: &Layout,
              incoming: &BTreeMap<String, BTreeSet<String>>,
              object: &Object,
              entry: bool,
          ) -> ModuleSource {
              let (header, external_bindings) = use_block(project, layout, object);
              let exposure = exposure_of(
                  incoming,
                  object,
                  entry || project.is_exported(&object.name),
              );
              let (body, public) = match rewrite(
                  project,
                  layout,
                  object,
                  exposure,
                  &external_bindings,
              ) {
                  Some(rewritten) => (rewritten.text, rewritten.public),
                  None => (object.body.clone(), false),
              };
              let mut text = format!("{header}{body}\n");
              if let Some(module) = layout.module(&object.name) {
                  if !layout.tests_in(module).is_empty() {
                      text.push_str(&test_block(module));
                  }
              }
              ModuleSource { text, public }
          }
      - id: rewrite
        type: ItemFn
        code: |
          fn rewrite(
              project: &Project,
              layout: &Layout,
              object: &Object,
              exposure: Exposure,
              external_bindings: &BTreeSet<&str>,
          ) -> Option<Rewritten> {
              let file = parse_file(&object.body).ok()?;
              let source = Source::new(&object.body);
              let mut edits = visibility_edits(&file, &source, exposure, &project.root_exports);
              let no_aliases = BTreeSet::new();
              let module_aliases = project.module_aliases.get(&object.name).unwrap_or(&no_aliases);
              edits
                  .extend(
                      path_edits(
                          &file,
                          &source,
                          layout,
                          &project.qualifiers,
                          module_aliases,
                          external_bindings,
                      ),
                  );
              Some(Rewritten {
                  text: apply_edits(&object.body, edits),
                  public: exposure == Public,
              })
          }
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/root.rs
      nodes:
      - id: lib_source
        type: ItemFn
        code: |
          pub fn lib_source(modules: &str, project: &Project, layout: &Layout) -> RustirResult<String> {
              let mut text = String::from("#![allow(unused_imports)]\n\n");
              text.push_str(modules);
              if !project.root_exports.is_empty() {
                  text.push('\n');
              }
              for export in &project.root_exports {
                  let module = layout
                      .module(&export.target)
                      .filter(|_| !layout.is_hosted(&export.target))
                      .ok_or_else(|| invalid_export(export))?;
                  let gate = conjoin(
                      [
                          project.gates.get(&export.target).map(String::as_str),
                          export.gate.as_deref(),
                      ]
                          .into_iter()
                          .flatten(),
                  );
                  text.push_str(&gate_attribute(gate.as_deref()));
                  let target = &export.target;
                  if export.name == *target {
                      text.push_str(&format!("pub use crate::{module}::{target};\n"));
                  } else {
                      text.push_str(
                          &format!("pub use crate::{module}::{target} as {};\n", export.name),
                      );
                  }
              }
              Ok(text)
          }
      - id: main_source
        type: ItemFn
        code: |
          pub fn main_source(package: &str, module: &str) -> String {
              format!("use {package}::{module}::main;\n")
          }
```
Result Stats: id=1875173984, total: 10309, in: 2777, out: 251, read: 7281, total: 0
Tool:
```yaml
id: call_0c60d6dfed734968a154d4c039f112b2
tool: ast_retrieve
arguments:
  outline:
  - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/parser/facade.rs
  - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/tree.rs
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/test/root.rs
    text: Alpha as Alias
  - paths:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/test/module.rs
    text: Receiver
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit
    pattern: "format!\\([^\"]*\".*use |ItemUse|rustfmt"
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - target
    - node_modules
    limit: 25
  reason: "Ich verifiziere, ob Re-Exports die Quellreihenfolge übernehmen und ob später im Rendering noch eine Sortierung stattfindet."
```
/call call_0c60d6dfed734968a154d4c039f112b2
ToolResult:
```yaml
id: call_0c60d6dfed734968a154d4c039f112b2
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit
      matches:
      - path: imports.rs
        matches:
        - "format!(\"{}use crate::{module}::{name};\", gate_attribute(gate))"
        - ".map(|path| (format!(\"use {path};\"), local_name(path)))"
      - path: paths.rs
        matches:
        - "use syn::{File, ItemUse, UseTree};"
        - "fn visit_item_use(&mut self, item: &'ast ItemUse) {"
      - path: root.rs
        matches:
        - "text.push_str(&format!(\"pub use crate::{module}::{target};\\n\"));"
        - "&format!(\"pub use crate::{module}::{target} as {};\\n\", export.name),"
        - "format!(\"use {package}::{module}::main;\\n\")"
      - path: test/module.rs
        matches:
        - "assert!(rendered.text.contains(& format!(\"use {import};\")));"
        - "assert!(rendered.text.contains(& format!(\"use {local}::Receiver;\")));"
  outline:
    results:
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/parser/facade.rs
      nodes:
      - id: 7zKjIH|JuLL57
        excert: use std::collections::BTreeMap;
      - id: Sources
        excert: "pub type Sources = BTreeMap<PathBuf, (String, File)>;"
      - id: root_exports
        excert: "pub fn root_exports(root: &Path, sources: &Sources) -> RustirResult<Vec<RootExp…"
      - id: invalid
        excert: "fn invalid(root: &Path, message: impl Into<String>) -> RustirError {"
      - id: explicit_paths
        excert: "fn explicit_paths(     tree: &UseTree,     prefix: &mut Vec<String>,     out: &…"
      - id: explicit_leaf
        excert: "fn explicit_leaf(     prefix: &[String],     target: &str,     name: &str,     …"
      - id: Module
        excert: "struct Module<'a> {"
      - id: impl_Module____
        excert: "impl Module<'_> {"
        children:
        - id: impl_Module____.resolve
          excert: "fn resolve(&self, sources: &Sources, path: &[String]) -> Option<String> {"
      - id: source
        excert: "fn source<'a>(     sources: &'a Sources,     path: &Path, ) -> Option<(&'a Path…"
      - id: visibility
        excert: "fn visibility(item: &Item) -> Option<&Visibility> {"
      - id: 6j4GOJ|oktpjN
        excert: "#[cfg(test)]"
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/tree.rs
      nodes:
      - id: dQL2Zq|PcCGtd
        excert: use std::collections::BTreeMap;
      - id: write_crate
        excert: "pub fn write_crate(     project: &Project,     target: &Path,     fold_below: u…"
      - id: write_sources
        excert: "pub fn write_sources(     project: &Project,     target: &Path,     fold_below:…"
      - id: validate_exports
        excert: "fn validate_exports(project: &Project) -> RustirResult<()> {"
      - id: module_file
        excert: "fn module_file(src: &Path, module: &str) -> PathBuf {"
      - id: hosted_file
        excert: "fn hosted_file(src: &Path, module: &str) -> PathBuf {"
      - id: write_file
        excert: "fn write_file(path: &Path, text: &str) -> RustirResult<()> {"
      - id: Summary
        excert: "struct Summary {"
      - id: write_directory
        excert: "fn write_directory(     layout: &Layout,     declared: &BTreeMap<&str, &Declare…"
      - id: write_modules
        excert: "fn write_modules(     project: &Project,     src: &Path,     fold_below: usize,…"
      - id: test_only_report
        excert: "fn test_only_report<'a>(     names: impl IntoIterator<Item = &'a str>,     layo…"
      - id: prepare_target
        excert: "fn prepare_target(target: &Path) -> RustirResult<()> {"
      - id: is_generated
        excert: "fn is_generated(target: &Path) -> bool {"
      - id: dM8LnU|SR2M9J
        excert: "#[cfg(test)]"
  find:
    results:
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/test/root.rs
      nodes:
      - id: lib_adds_the_header_declarations_and_explicit_reexports
        code: |
          #[test]
          fn lib_adds_the_header_declarations_and_explicit_reexports() {
              let layout = layout_of(
                  &[("Alpha", Struct), ("run", Function)],
              );
              let mut project = Project::new("demo".into());
              project.root_exports = vec![
                  export("Alias", "Alpha", None), export("Alpha", "Alpha", None)
              ];
              let text = lib_source("pub(crate) mod a;\n", &project, &layout).unwrap();
              assert_eq!(
                  text,
                  "#![allow(unused_imports)]\n\npub(crate) mod a;\n\npub use crate::a::alpha::Alpha as Alias;\npub use crate::a::alpha::Alpha;\n"
              );
          }
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/test/module.rs
      nodes:
      - id: external_module_bindings_are_not_rewritten_as_internal_paths
        code: |
          #[test]
          fn external_module_bindings_are_not_rewritten_as_internal_paths() {
              for (import, local) in [
                  ("futures::channel::oneshot", "oneshot"),
                  ("futures::channel::oneshot as receiver", "receiver"),
              ] {
                  let mut project = Project::new(PathBuf::from("/p"));
                  project.qualifiers.insert(local.into());
                  let body = format!(
                      "fn check() {{ use {local}::Receiver; {local}::channel(); crate::{local}::channel(1, 2); }}"
                  );
                  project
                      .objects
                      .insert(object("check", Function, &body, &[import, "channel"]));
                  project
                      .objects
                      .insert(
                          object(
                              "channel",
                              Function,
                              "fn channel(_: usize, _: usize) {}",
                              &[],
                          ),
                      );
                  let layout = Layout::new(&project.objects, &project.gates);
                  let incoming = dependents(&project.objects);
                  let check = project.objects.get("check").unwrap();
                  let rendered = module_source(&project, &layout, &incoming, check, false);
                  let channel_module = layout.module("channel").unwrap();
                  assert!(rendered.text.contains(& format!("use {import};")));
                  assert!(rendered.text.contains(& format!("use {local}::Receiver;")));
                  assert!(
                      rendered.text.contains(&
                      format!("{local}::channel(); crate::{channel_module}::channel(1, 2);"))
                  );
              }
          }
```
Result Stats: id=1988519412, total: 12235, in: 1987, out: 237, read: 10011, total: 0
Tool:
```yaml
id: call_b9186b0ec457462394da9c65b8c958b2
tool: ast_retrieve
arguments:
  read:
  - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/parser/facade.rs
    ids:
    - root_exports
    - explicit_paths
  find:
  - paths:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/paths.rs
    name: visit_item_use
  search:
  - directory:
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit
    - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/parser
    pattern: fn (use_lines|lib_source|root_exports|rewrite|visit_item_use|external_imports_follow_the_internal_ones_sorted)\b
    file_include_mask:
    - '*.rs'
    file_exclude_mask:
    - '*.min.js'
    dir_exclude_mask:
    - target
    - node_modules
    intent: locate_for_edit
    limit: 20
  reason: Ich belege Quellreihenfolge und Importbehandlung mit den genauen Fundstellen.
```
/call call_b9186b0ec457462394da9c65b8c958b2
ToolResult:
```yaml
id: call_b9186b0ec457462394da9c65b8c958b2
result:
  search:
    results:
    - directory:
      - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit
      - /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/parser
      matches:
      - path: imports.rs
        nodes:
        - id: use_lines
          matches:
          - fn use_lines<'a>(
      - path: module.rs
        nodes:
        - id: rewrite
          matches:
          - fn rewrite(
      - path: paths.rs
        nodes:
        - id: impl_PathRewriter____.rewrite
          matches:
          - "fn rewrite(&self, idents: &[Ident]) -> Option<Edit> {"
        - id: impl_Visit__ast__for_PathRewriter____.visit_item_use
          matches:
          - "fn visit_item_use(&mut self, item: &'ast ItemUse) {"
      - path: root.rs
        nodes:
        - id: lib_source
          matches:
          - "pub fn lib_source(modules: &str, project: &Project, layout: &Layout) -> RustirResult<String> {"
      - path: test/imports.rs
        nodes:
        - id: external_imports_follow_the_internal_ones_sorted
          matches:
          - "fn external_imports_follow_the_internal_ones_sorted() {"
      - path: test/paths.rs
        nodes:
        - id: rewrite
          matches:
          - "fn rewrite(source: &str) -> String {"
      - path: facade.rs
        nodes:
        - id: root_exports
          matches:
          - "pub fn root_exports(root: &Path, sources: &Sources) -> RustirResult<Vec<RootExport>> {"
  find:
    results:
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/emit/paths.rs
      nodes:
      - id: impl_Visit__ast__for_PathRewriter____.visit_item_use
        code: |2
              fn visit_item_use(&mut self, item: &'ast ItemUse) {
                  if let UseTreePath(step) = &item.tree {
                      if self.external_bindings.contains(step.ident.to_string().as_str()) {
                          return;
                      }
                  }
                  let internal = leading_module(&item.tree)
                      .is_some_and(|name| self.is_relative(&name));
                  if !internal {
                      return;
                  }
                  let mut leaves = Vec::new();
                  renamed_leaves(&item.tree, &mut leaves);
                  if !leaves.iter().all(|leaf| self.qualifiers.contains(leaf)) {
                      return;
                  }
                  let first = item
                      .attrs
                      .first()
                      .map_or(item.use_token.span, |attr| attr.pound_token.span);
                  self.edits
                      .push(Edit {
                          start: self.source.start_of(first),
                          end: self.source.end_of(item.semi_token.span),
                          text: String::new(),
                      });
              }
  read:
    results:
    - path: /home/user/xyan/xy.ai.workbench/ast-engines/rustir/src/parser/facade.rs
      nodes:
      - id: root_exports
        type: ItemFn
        code: |
          pub fn root_exports(root: &Path, sources: &Sources) -> RustirResult<Vec<RootExport>> {
              let mut exports = Vec::new();
              for item in &sources[root].1.items {
                  if !matches!(visibility(item), Some(Visibility::Public(_))) {
                      continue;
                  }
                  match item {
                      Use(import) if import.leading_colon.is_none() => {
                          let mut entries = Vec::new();
                          explicit_paths(&import.tree, &mut Vec::new(), &mut entries)
                              .map_err(|message| invalid(root, message))?;
                          let predicates = cfg_predicates(&import.attrs);
                          let gate = conjoin(predicates.iter().map(String::as_str));
                          for (path, name) in entries {
                              let segments = match path.first().map(String::as_str) {
                                  Some("crate" | "self") => &path[1..],
                                  _ => &path[..],
                              };
                              let scope = Module {
                                  file: root,
                                  items: &sources[root].1.items,
                                  nest: Vec::new(),
                                  root: true,
                              };
                              let target = scope
                                  .resolve(sources, segments)
                                  .ok_or_else(|| {
                                      invalid(
                                          root,
                                          format!(
                                              "cannot resolve public re-export `{}` to a directly defined public object",
                                              path.join("::")
                                          ),
                                      )
                                  })?;
                              exports
                                  .push(RootExport {
                                      name,
                                      target,
                                      gate: gate.clone(),
                                  });
                          }
                      }
                      other => {
                          let (name, _) = describe(other)
                              .ok_or_else(|| {
                                  invalid(
                                      root,
                                      "only direct public objects and explicit internal re-exports are supported",
                                  )
                              })?;
                          exports
                              .push(RootExport {
                                  target: name.clone(),
                                  name,
                                  gate: None,
                              });
                      }
                  }
              }
              Ok(exports)
          }
      - id: explicit_paths
        type: ItemFn
        code: |
          fn explicit_paths(
              tree: &UseTree,
              prefix: &mut Vec<String>,
              out: &mut Vec<(Vec<String>, String)>,
          ) -> Result<(), &'static str> {
              match tree {
                  UseTreePath(path) => {
                      prefix.push(path.ident.to_string());
                      explicit_paths(&path.tree, prefix, out)?;
                      prefix.pop();
                  }
                  Group(group) => {
                      for entry in &group.items {
                          explicit_paths(entry, prefix, out)?;
                      }
                  }
                  Name(name) => {
                      let name = name.ident.to_string();
                      explicit_leaf(prefix, &name, &name, out)?;
                  }
                  Rename(rename) => {
                      explicit_leaf(
                          prefix,
                          &rename.ident.to_string(),
                          &rename.rename.to_string(),
                          out,
                      )?;
                  }
                  Glob(_) => return Err("public glob re-exports are not supported"),
              }
              Ok(())
          }
```
Result Stats: id=840631581, total: 13737, in: 1716, out: 70, read: 11951, total: 0
Tool:
```yaml
id: call_1c3a1c41b70a48519806fde78ff3eaf3
tool: run_command
arguments:
  items:
  - id: runTests
    cwd: /home/user/xyan/xy.ai.workbench/ast-engines/rustir
  reason: "Ich führe die vorhandenen Tests aus, darunter den Test zur Reihenfolge interner und externer Imports."
```
/call call_1c3a1c41b70a48519806fde78ff3eaf3
ToolResult:
```yaml
id: call_1c3a1c41b70a48519806fde78ff3eaf3
result:
  results:
  - index: 0
    stdout: |
      OK: 350 tests passed
```
Result Stats: id=743482754, total: 14017, in: 148, out: 249, read: 13620, total: 0
Die gerenderten `use`-Deklarationen werden **deterministisch ausgegeben, aber nicht als ein gemeinsamer Block alphabetisch sortiert**.

- **Import-Header der Module** (`src/emit/imports.rs`): Zuerst kommen interne Importe, sortiert nach Objektnamen statt nach dem gerenderten `crate::`-Pfad. Danach folgen interne Alias-Importe, sortiert nach ihrem erzeugten Text (einschließlich eines etwaigen `#[cfg]`-Präfixes), und zuletzt externe Importe, lexikografisch nach der erzeugten `use`-Zeile. Alle drei Gruppen verwenden `BTreeSet`.
- **`pub use` in `lib.rs`** (`src/emit/root.rs`): Die Re-Exports folgen der Reihenfolge im Quellcode, auch innerhalb gruppierter Re-Exports. Sie werden nicht zusätzlich sortiert.
- **Erhaltene `use`-Deklarationen in Funktionskörpern** bleiben an ihrer ursprünglichen Position.

Der vorhandene Test zur Reihenfolge interner und externer Importe ist grün; insgesamt sind **350 Tests bestanden**. Keine Dateien geändert.

Ist die Reihenfolge dann global oder pro gerenderte Datei?
Result Stats: id=1763980065, total: 14126, in: 309, out: 96, read: 13721, total: 0
Die Reihenfolge gilt **pro gerenderter Datei**, nicht global über den Crate hinweg. Jedes Objektmodul – auch jedes gerenderte Testmodul – bekommt seinen eigenen `use`-Header: zuerst direkte interne Importe, dann interne Alias-Importe, zuletzt externe Importe.

Für `lib.rs` gilt separat: Die `pub use`-Re-Exports folgen der Quellreihenfolge und werden nicht zusätzlich sortiert.

Das:
use std::sync::Arc;
use std::vec::Vec;
use memmap2::Mmap;
Hat sich nach so veränert:
use memmap2::Mmap;
use std::sync::Arc;
use std::vec::Vec;

Warum wenn die Reihenfolge stabil sein sollte. Der restliche Inhalt hat sich nicht verändert.
Result Stats: id=404511473, total: 14520, in: 215, out: 322, reason: 114, read: 13983, total: 0
Thinking:
**Checking external injection paths**
Thinking Meta: {"type":"reasoning","id":"rs_0b875357dd08ccf4016b21c1083ce487d28ccd2d7aa7e735d0","summary":[{"type":"summary_text","text":"{{reasoning-text-0}}"}],"content":[],"encrypted_content":"gAAAAABrIcENsmkE5k42FPJqsfWHz_FECjTTKxYfKLryaZdVP51maUeDr3pLOE2mrt2zzqic-b06hL0TUl_nDaebKKkCPK--nEOG9RrB0nAoh717vq4bRq0XOc9hqH0jUdgZZp7pq5zA6fWzdEphilspA_Q8sMPv8nhIP6WpyU7iymXLWKGBkXgKcqshA4gXVgP11Xyh4pT8g_94qk5OUOV_W75-ZbWmTwJRP_aMeh0EAbkNMo5uEX4NyS5YkdnPknW6-vgpMiH3OhShy6tEpG6rSGjk9WJ_MOL3C_AKf9zNyKbJcqI1ZzyniiJHGpXfs6dN5SeJQEK1JvOJwQY_rQjJpruA4DJoPSTirovJVu34caQFdvwHD7hscjzz1lSnTFntDs0MiRKsbuIARSOM5uupFSWQ05a9suwov2PGF2gztn_q7fhx2pQ49ZXBvporotvUWkUbiL0xe-NUC87kGIcifnhSk29YocqQ2ZuO_SRLdasQMyeF22kUnOCgCKr6HzDmaV2cLxOP3btmk7HXIIFmz58-3Q282nGiMV8Vc6tF5i9JhNWnd1-9TVzlPJ9lcH3kG5AHrnkJ2-88WjDUv5NldhQKrOyK91-yc4aXilmVQlpVI-UxRQgY15-CyErG8jtJ0QCF4OGaoBxbzx-uqL6Jo7MY-Iq0icNne0IoKCGWkkFFNnkZjefQ3XiXnquyzMV_ei9759i4XmpP4f7HOMuCmh9xAs8u69Vw-wEeKwwNRPjd7sXjjS0Uh8XWvUbd0wjgRONVP7JbSAVQWG5OtqYl4jpXv7YQFducVvfCBOpGplU63rtKTbZBfX1lbLOXOlT5_yg6db7OQsEBn3X9NIaebJmYFuNIUC6fLPZdzeSlylxJfomDZi8AbFbx7Z_2ybK-1YWHECgh7JsEmEB_RBEaKG-i-GIHKPUpOIrpuYGYzwdbGo8BMTaRnTFo1wAchyFk79Zvc7IS3tEw6pXGEcrelbcTSBY3lWKsU-ISYh85NbR9yRnbnbbRnYKl-Gb1GHjZhsPlNpD7aalYisZFXL874qcNZCpBuFeZeULhZYP8_a_HQ7QbN-HY9CXU4IGJg1YeHh_UreXmlhj5v-SVOk98-Zr57ofXIKPvGeXvflaWzrimFz4DHOq8FEs2-33uHk3d8sPbyVJtxC3cLxkz4ZvWyJHVPAW40B0td2p2ma6euBhF0_XWLcwpf36IaNFdHkpfyAmtdIkQVmc84gWkWO9qxlBNR6xd9yynH0RwJgLNppuFPg-v4-uLqUB7v5FalVNzk9C0nHXdg_H9t-2eHulloHSS6cYTC2BbXt-cj5soiYuZ1HpMY_W51kq7t_EkzlBfAwBNmnfHI-vnvAjmEn1LvRFzxvwuz-anGXrdUQZMvf0h4fXuThd-YsJtb469HS7nPG_x_cpQXMis9yBMVWzwKKJo0errlsvvZiEe_0enMXHXmZV2ulvVm4_1jIEFGqb7vbLTai8IggZq-haRE-TVfVQkiUHJiiE_-et7-mapus-p4GE5mdWWh2yUt6TgOE8n17RebgAjEkVthS4892j7s5ztKoTVX4fYnVgqM8tuBSp3sxfk90Ngro5rlx7jnzuL04E2AJzpOQTK9Fr7wnPxGFZfwA0OMViChhKEMT1l7QORp07LcFUsNokTMHwnKPDI2xPrs0djDlhEEMM2bMlTojb-2qCfZz-GEj-MYkOr8ScCz3Tt4FLuJFT95RU4rE0OmMMptfKe-AcdlJiIpVe8pwAHKI_KuY7HOJ8d1nQard33-GggzCbnlaU0XmdqKMGGvmRf4fgqQprK6ok8HO9fm_AWTq2fOFG3IOaZpGwhcQ_ZWGNWMEkBrgMVhpApkdo7vgpSU8Yr4UJLp7A5POq1xwKsPjSDa7eM-fz3K5r9Wy7Dd-fk24UjcUBoXsZ3IOUZZpvRYOOxQGHycSdENT3FVhpM3Vjd2CtUp9PNmSRphTW1SSSuB3RNvoFthg7Ae97ybSEVkYi1bxivo7zqX7Bx83Sb-SMJrIaEdYPwaQT9mb6y4XTakTTkeizYwRS1-hRLBChTCK1zyUf7nJasKs8-F2VDRpn6cqrFduSTWiQL6AKUXi5q9ZsaH-AjBc87jB2PjL6DiDVCBr2Jt91ekHhulYJwYcVCS1qZLtTvilKJXm4MvyhYvOt-orpWaKogXiW5zgHov0n5lwRt8g_Wj0ODmQtYsixT0G8AQIH_lLyLV3cLFDqLFkp7jNYkP6A8AFKJ8jpGVKROl061lOkpaccaL02PNoE87Q0r4VJ1MMvfIVDJYHYWGnOPP67XUylSTrpPjMCdx0Rx9Rd22_JBhCAKfmN3EZb9sTaXRMNpvWMp_4lTLUsmkcBK_r0BPuw_C6nv2h7AFk-k7I6WQbt7YI9IirVcX2b5PVOmND2_nvIAzvHAY63wStw8EgnS_I2DxPOrf48ivzE1RNybyV8O-qDjDOFLAAYjxWZaCPGpjzE6btwn6-NTRbYCwqGoTagdn9isfwEh6HyvI_NJMS76VYfedSDxXf-Tmd2B-xTCDaeDXov4OqFABz8oQHgkDBSOj-O0Pf1ZQiJDZmD4FvRyLd6G1OoyLdye2HJroxW4lLqeVmmOaD1hJ5GY_Tk1ztFviUx2adT0XPqZZWXF1nTa5s857jJom98Tq08VvT6Dyrw3GcVI0QzIX4pMvYr8H-F_o9DIZphiyg84y9-qfq0FypmHaktO9NPFndFqcCkPogsmOC__uNhSUbfp2HXZTATv6aEb_tZATr0dIRSikGOqLBHocS84b2EqBgDhM8bY8Thzb_lNYqL5CG2jiiwLwUiHHmkicAQSk9Xe12kS5P0ozAhTr1x8mqJw4ajFv1h3bOO2M1XwKOiJi_eC0lC3DdcJV_mGo9OgRDY3x48X-bKvLqi5TZmc8ZUKHW5t8hy-i-CFPURxwbh0KAysAUwl5pGEmkqnpctS4jxO0uHz_g5qGGqKQ-FiG6cQUWGtqkRhENhD0hIWOg9SFXXoKOvdAd2CdrbwaunBOkcIAt-xc4ov6Y_TbXY8WWfPoIVKDaVqrDzVsucJBGcjl2kGtV4KV1QNHdaZfzaD6KRH-R_FzLAV3ycLdBZi7aqQBbSD26xn7lVzHanNUIz1xw5y9OzA71I2RrC8KeYcqNVaXI4qZ4s6fGeJqNG0qGFjbdPs8V3Rjl4ELvmgWnCxZsCcyE6IZn00bQtkhEGMCONzZwRFhhkPEl3A9WfwWtolbTic50LUFnccB6dcxk8nooVD1fJG_JFhPx9u_P1vqCFqz-pXsDpVWSNIuhWjK3EWcQzCfhsmG8r-5URX4y49iJd1jEMegmJ-LS6G-0LsTPId58pdOZh5EpDeqa3NSGnIgVWlbUhL5O_lHBabw2c1x681lAIOr4s8xCgM4_qIfWf3zqlwRYjV119W4zXIQsiwIjNhfStccfiVQVl5GQe5d1my5i4rxSQNlsEKI4bcaM02xf_Bhidi9FdjZdSFY1fERk16t5hUE7dLfeUdVjx4czRIhSq0bW9wuFxC9b8vlq-0VY2Y6qDAfsSbCA3toHQpFq_t4_M7ByLOd-eQOaYy65061xkaK7Ay-4Z_Zm2W4hPFtQw0yo87sF_LRKZ8me72YNZe2jBOfRp0swbx-hXEoI3r__j5IijxwGwi3H2bRfEhvT70XKUCmk9oHyGzxdpujFiSkXrhutd-FASLO9JtGOwoFmnscgvgBkYTvEgYBMlRrLMsB0kWnIYgxUXZzkxHKNC5gC_cuDCJzUFHspG7YIgR177i8sk9iwc8f8jstbnbkX6y05mvleUNVIskXN24FZs_hShnmzQCCWvPK94ku9Lot3PxFsiZZwAgMndyOgRlDc81Z24TUxisL5Z5hYkHXOf6xa9bbY6Nv1Ak2OT_OLhf7csi_7M4uCejdmuelaHdBFF0a-SJy26f1XhW5JRU-5AMJW-CXriUaE6rJett2ISTb2mzZApaaLZlfb2maSsJf25jUdpDHcfwu4tZjMfYIlWMSN0UuU98fG1aPgYhUvEdBYoNMx49Mnhft2ocHEQfbdSrxnbj6_-K88iAP8lDHNS2puGjhTuewfknWxYrMU4H_SuCpOb-sox3lgzF8zGlTFRY_8L8Sq2QRPN-tKpidtNDQimXmxQ64qVMBrjs8q9n7xTaj0LHvUr8fq08VaG9hgUZ6NZi1jE0-KO0KRgwQN8veocDavawJIO__n_PpTRZczERfL_frnYqZUyh_OQjgK17FOCO-HME4L7JsTFd7Cxug5d19n2ahvX5i-hqs9WGHphU5JqCCeSSFiq1wA6c7X9cUyafiY3EaRJyDWmqb4i68ChY8B1SjNWUFKnt5SGLolzt4PgohuM5HuGwde6VOOavfGeig4dh1bAebB_DwSoQ5L3Eh718wiTIFcqMGfdbFvM6oXheIRaxN-O3nYrw0m3KJHcemtoxS4iz4xREWye9Mpu3MZI_B1q1z8WCD7verw2CSS8eOo0a3A2f6yECIevrPokQvHBezCrq0Ua6GAP5_0dD_afGMnXfUO4ni4Zcxwf9urmi0iwvBL04hcx_z2COSLxfxbejkMVfJ1a6F3L6sGvxLv-xymL2TngqR-JpMYKwScWVz0m7L-iVwSDYIDF6KQDsxHwG5-3S_srge_d0lckVAx4K4FX8POBMomofT1yildlDTMKd6FcahBNOMzO0l9c3z76m8xqJZymNFOnnk93hgMmiPeS3syCJloM-6Dh1DU-5LnPmeSFSdFf2RJIFxKRou3Cg77qn-dk7mzs05W1Te4OZKlqgylCLfU55EsGpyW5CN6nQ4rZ3pqtIsV1Coyqqt6qma_emDskzUw8-U5Ud0Yx3w5cn1NZ0uWGXxRMhuAKaQUTB6CJrjwXJnfvR2TdqNu5kdSC5FKiL7CW-8SfoWv_KccbahFYF97CIyEPyKISxavrAQA1tkIydERvQezMewgd6c1SCJtfr11Fc5rGixeZOrWldXRJMHnq_r99fTHYcmKbXkXiHuHcAoBNy3vyj0nYmxpb9zYSlenkN6MUjx9EC_xpwtmrwpx6BH6FeXSklaZ3LEuGLqB7dS7oxA72xsMBX1eJmHDYS6Pqjtb_hz4R9a0327bkxF4ALNbgazu_XIdILHOK4WcJ6drm3WRr5JELg9FZvw4TQh1tIGt3tX_LGPdxz_pO4fQEjJYWJyRFnT7SzlQq5sqP1lej3Uys-zaanIUx_t6MmTXmap8EdtXIcKx0DizUoXaWjEO0Plm6aHALdKk87h8WUDWk15_7WgcdcJaWJEenu2exnBgCJObGpBYPnbYfcfmAGb9-4BZna1qSogcMA3hF0"}
Die zweite Reihenfolge ist genau die, die rustir für **generierte externe Imports** erzeugt: Es sortiert sie pro Datei lexikografisch nach der gesamten `use`-Zeile. Dabei kommt `memmap2` vor `std`; die Standardbibliothek bekommt keinen Vorrang.

**Stabil heißt hier: Gleiche Eingabe ergibt dieselbe Ausgabe.** Es heißt nicht, dass die Reihenfolge aus der Quelldatei erhalten bleibt. Wenn du die Quelldatei mit der gerenderten Datei vergleichst, ist die Änderung deshalb erwartbar – auch wenn der restliche Inhalt gleich geblieben ist.

Wenn du dagegen **zwei Renderläufe mit derselben Eingabe und derselben rustir-Version** vergleichst, erklärt die Sortierung den Unterschied nicht: Wenn alle drei Zeilen zum generierten Import-Header gehören, kann der aktuelle Renderer nur die zweite Reihenfolge ausgeben. Waren das zwei Renderausgaben oder die Quelldatei und ihre Renderausgabe?

