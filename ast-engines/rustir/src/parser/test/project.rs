use super::*;
use crate::error::NameConflict;
use std::path::PathBuf;
use crate::ir::ObjectKind;
use crate::error::RustirError::{NameConflicts, NotFound, Parse};
use std::env::temp_dir;
use std::fs::{create_dir_all, remove_dir_all, write};
fn scratch(name: &str) -> PathBuf {
    let dir = temp_dir().join(format!("rustir-parser-{name}-{}", std::process::id()));
    let _ = remove_dir_all(&dir);
    create_dir_all(&dir).unwrap();
    dir
}
fn write_fixture(dir: &Path, relative: &str, text: &str) {
    let path = dir.join(relative);
    create_dir_all(path.parent().unwrap()).unwrap();
    write(path, text).unwrap();
}
#[test]
fn missing_directory_is_not_found() {
    let dir = scratch("missing").join("absent");
    assert_eq!(parse_project(& dir), Err(NotFound(dir.clone())));
}
#[test]
fn empty_directory_yields_empty_project() {
    let dir = scratch("empty");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.root, dir);
    assert!(project.objects.is_empty());
}
#[test]
fn objects_are_keyed_by_name_regardless_of_module() {
    let dir = scratch("names");
    write_fixture(&dir, "a.rs", "pub struct Foo { b: Bar }");
    write_fixture(&dir, "sub/b.rs", "pub struct Bar; pub fn make() -> Foo { todo!() }");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.objects.len(), 3);
    assert_eq!(
        project.objects.get("Foo").unwrap().dependencies, vec!["Bar".to_string()]
    );
    assert_eq!(
        project.objects.get("make").unwrap().dependencies, vec!["Foo".to_string()]
    );
    assert!(project.objects.get("Bar").unwrap().dependencies.is_empty());
}
#[test]
fn unknown_names_are_not_dependencies() {
    let dir = scratch("unknown");
    write_fixture(&dir, "a.rs", "pub struct Foo { v: Vec<String> }");
    let project = parse_project(&dir).unwrap();
    assert!(project.objects.get("Foo").unwrap().dependencies.is_empty());
}
#[test]
fn impl_blocks_become_objects_depending_on_their_type() {
    let dir = scratch("impls");
    write_fixture(&dir, "a.rs", "pub struct Foo; pub trait Contract {} pub struct Out;");
    write_fixture(
        &dir,
        "b.rs",
        "impl Contract for Foo { fn get(&self) -> Out { todo!() } }",
    );
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.objects.get("Foo").unwrap().body, "pub struct Foo;");
    let block = project.objects.get("impl Contract for Foo").unwrap();
    assert_eq!(block.kind, ObjectKind::Impl);
    assert_eq!(block.dependencies, vec!["Contract".to_string(), "Foo".to_string()]);
    let member = project.objects.get("impl Contract for Foo::get").unwrap();
    assert!(member.dependencies.contains(& "Out".to_string()));
    assert!(member.dependencies.contains(& "impl Contract for Foo".to_string()));
    assert_eq!(
        project.members.get("impl Contract for Foo::get").map(String::as_str),
        Some("impl Contract for Foo")
    );
    assert_eq!(project.objects.get("Contract").unwrap().body, "pub trait Contract {}");
}
#[test]
fn method_calls_link_to_inherent_members_without_edges() {
    let dir = scratch("method-links");
    write_fixture(
        &dir,
        "a.rs",
        "pub struct Foo; impl Foo { pub fn new() -> Foo { Foo } \
         pub fn run(&self) { self.helper() } fn helper(&self) {} }",
    );
    let project = parse_project(&dir).unwrap();
    let run = project.objects.get("impl Foo::run").unwrap();
    assert!(run.dependencies.contains(& "impl Foo::helper".to_string()));
    let new = project.objects.get("impl Foo::new").unwrap();
    assert!(! new.dependencies.contains(& "impl Foo::helper".to_string()));
}
#[test]
fn path_calls_link_to_members_when_the_type_is_named() {
    let dir = scratch("path-links");
    write_fixture(
        &dir,
        "a.rs",
        "pub struct Foo; impl Foo { fn new() -> Foo { Foo } } \
         pub fn make() -> Foo { Foo::new() }",
    );
    let project = parse_project(&dir).unwrap();
    let make = project.objects.get("make").unwrap();
    assert!(make.dependencies.contains(& "impl Foo::new".to_string()));
}
#[test]
fn impl_for_foreign_type_depends_on_the_local_trait() {
    let dir = scratch("trait-owner");
    write_fixture(&dir, "a.rs", "pub trait Loader {}");
    write_fixture(&dir, "b.rs", "impl Loader for Vec<u8> {}");
    let project = parse_project(&dir).unwrap();
    let block = project.objects.get("impl Loader for Vec<u8>").unwrap();
    assert_eq!(block.dependencies, vec!["Loader".to_string()]);
    assert_eq!(project.objects.get("Loader").unwrap().body, "pub trait Loader {}");
}
#[test]
fn impl_with_only_a_local_type_in_the_signature_depends_on_that_type() {
    let dir = scratch("signature-owner");
    write_fixture(&dir, "a.rs", "pub struct Config;");
    write_fixture(
        &dir,
        "b.rs",
        "impl From<Config> for String { fn from(_: Config) -> String { todo!() } }",
    );
    let project = parse_project(&dir).unwrap();
    let block = project.objects.get("impl From<Config> for String").unwrap();
    assert_eq!(block.dependencies, vec!["Config".to_string()]);
    assert_eq!(project.objects.get("Config").unwrap().body, "pub struct Config;");
}
#[test]
fn impl_without_any_local_name_is_kept_without_dependencies() {
    let dir = scratch("dropped");
    write_fixture(&dir, "a.rs", "pub struct Foo;");
    write_fixture(&dir, "b.rs", "impl Default for Vec<u8> {}");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.objects.get("Foo").unwrap().body, "pub struct Foo;");
    let block = project.objects.get("impl Default for Vec<u8>").unwrap();
    assert!(block.dependencies.is_empty());
}
#[test]
fn all_conflicts_are_reported_together() {
    let dir = scratch("conflicts");
    write_fixture(
        &dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nedition = \"2021\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[dependencies]\ncandle-core = \"1\"\nmemmap2 = \"1\"\n",
    );
    write_fixture(&dir, "src/lib.rs", "mod a; mod b; mod c;");
    write_fixture(&dir, "src/a.rs", "pub enum DType { F32 } pub fn twice() {}");
    write_fixture(&dir, "src/b.rs", "pub enum Advice { WillNeed } pub fn twice() {}");
    write_fixture(&dir, "src/c.rs", "mod adapter; mod mmap;");
    write_fixture(
        &dir,
        "src/c/adapter.rs",
        "use crate::a::DType; fn convert(d: candle_core::DType) -> DType { match d { candle_core::DType::F32 => DType::F32 } }",
    );
    write_fixture(
        &dir,
        "src/c/mmap.rs",
        "use crate::b::Advice; struct MmapAdvisor; impl MmapAdvisor { fn advise(&self, advice: Advice) { let _ = match advice { Advice::WillNeed => memmap2::Advice::WillNeed }; } }",
    );
    let expected = vec![
        NameConflict { name : "Advice".into(), files : vec![dir.join("src/b.rs")],
        external_paths : vec!["memmap2::Advice".into()], }, NameConflict { name : "DType"
        .into(), files : vec![dir.join("src/a.rs")], external_paths :
        vec!["candle_core::DType".into()], }, NameConflict { name : "twice".into(), files
        : vec![dir.join("src/a.rs"), dir.join("src/b.rs")], external_paths : Vec::new(),
        },
    ];
    assert_eq!(parse_project(& dir), Err(NameConflicts(expected)));
}
#[test]
fn external_names_are_listed_once_without_external_conflicts() {
    let dir = scratch("external-names");
    write_fixture(&dir, "Cargo.toml", "[dependencies]\nfirst = \"1\"\nsecond = \"1\"\n");
    write_fixture(&dir, "a.rs", "use second::Kind; fn a(_: Kind, _: first::Kind) {}");
    write_fixture(&dir, "b.rs", "use first::Other; fn b() { Other(); }");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.external_objects.len(), 2);
    assert_eq!(project.external_objects["Kind"].path, "first::Kind");
    assert!(project.external_objects["Kind"].is_type);
    assert_eq!(project.external_objects["Other"].path, "first::Other");
    assert!(! project.external_objects["Other"].is_type);
    assert!(! project.objects.contains("Kind"));
    assert!(! project.objects.contains("Other"));
}
#[test]
fn an_import_used_as_a_type_conflicts_but_value_imports_do_not() {
    let dir = scratch("imported-type-conflicts");
    write_fixture(&dir, "Cargo.toml", "[dependencies]\ndep = \"1\"\n");
    write_fixture(&dir, "a.rs", "struct DType; struct Make; struct Limit;");
    write_fixture(
        &dir,
        "b.rs",
        "use dep::{DType, Make, Limit}; fn f(_: DType) { Make(); let _ = Limit; }",
    );
    assert_eq!(
        parse_project(& dir), Err(NameConflicts(vec![NameConflict { name : "DType"
        .into(), files : vec![dir.join("a.rs")], external_paths : vec!["dep::DType"
        .into()], }]))
    );
}
#[test]
fn test_items_take_part_in_name_conflicts() {
    let dir = scratch("tests");
    write_fixture(
        &dir,
        "a.rs",
        "pub fn shared() {}\n#[cfg(test)]\nmod tests { pub fn helper() {} }",
    );
    write_fixture(&dir, "test/a.rs", "pub fn shared() {}");
    write_fixture(&dir, "b.rs", "#[cfg(test)]\nmod tests { pub fn helper() {} }");
    let Err(NameConflicts(conflicts)) = parse_project(&dir) else {
        panic!("expected name conflicts");
    };
    let names: Vec<&str> = conflicts.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["helper", "shared"]);
}
#[test]
fn invalid_syntax_is_a_parse_error() {
    let dir = scratch("syntax");
    write_fixture(&dir, "broken.rs", "fn {");
    assert!(matches!(parse_project(& dir), Err(Parse { .. })));
}
#[test]
fn declared_modules_become_qualifiers() {
    let dir = scratch("internal");
    write_fixture(&dir, "lib.rs", "mod a; mod b;");
    write_fixture(&dir, "a.rs", "use crate::b::Bar;\npub fn f() -> Bar { todo!() }");
    write_fixture(&dir, "b.rs", "pub struct Bar;");
    let project = parse_project(&dir).unwrap();
    assert!(project.qualifiers.contains("a") && project.qualifiers.contains("b"));
}
#[test]
fn objects_of_gated_out_of_line_modules_inherit_the_gate() {
    let dir = scratch("gated-files");
    write_fixture(&dir, "lib.rs", "mod a;\npub fn plain() {}");
    write_fixture(
        &dir,
        "a.rs",
        "pub fn f() {}\n#[cfg(test)]\n#[path = \"test/a.rs\"]\nmod tests;",
    );
    write_fixture(&dir, "test/a.rs", "pub fn helper() {}\nimpl Foo { fn t(&self) {} }");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.gates.get("helper").map(String::as_str), Some("test"));
    assert_eq!(project.gates.get("impl Foo::t").map(String::as_str), Some("test"));
    assert!(! project.gates.contains_key("f"));
    assert!(! project.gates.contains_key("plain"));
}
#[test]
fn root_directory_name_is_a_qualifier_without_manifest() {
    let dir = scratch("root_name");
    write_fixture(&dir, "resident/lib.rs", "pub struct Bar;");
    let project = parse_project(&dir.join("resident")).unwrap();
    assert!(project.qualifiers.contains("resident"));
}
#[test]
fn root_directory_name_is_ignored_when_it_is_not_an_identifier() {
    let dir = scratch("root_name_invalid");
    write_fixture(&dir, "my-dir/lib.rs", "pub struct Bar;");
    let project = parse_project(&dir.join("my-dir")).unwrap();
    assert!(project.qualifiers.is_empty());
}
#[test]
fn manifest_provides_package_and_dependencies() {
    let dir = scratch("manifest");
    write_fixture(
        &dir,
        "Cargo.toml",
        "[package]\nname = \"demo-app\"\n\n[dependencies]\nsyn = \"2\"\n",
    );
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.manifest.package.as_deref(), Some("demo-app"));
    assert!(project.manifest.dependencies.contains("syn = \"2\""));
    assert!(project.qualifiers.contains("demo_app"));
}
#[test]
fn the_configured_library_root_is_read_without_collecting_consumers() {
    let dir = scratch("configured-root");
    write_fixture(&dir, "Cargo.toml", "[lib]\npath = \".source/facade.rs\"\n");
    write_fixture(&dir, ".source/facade.rs", "pub fn main() {}");
    write_fixture(&dir, "examples/demo.rs", "fn main() {}");
    write_fixture(&dir, "tests/demo.rs", "fn main() {}");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.root_exports[0].target, "main");
    assert_eq!(project.binary_entry, None);
}
#[test]
fn cargo_bin_targets_are_not_library_objects() {
    let dir = scratch("bin-consumers");
    write_fixture(&dir, "Cargo.toml", "[package]\nname = \"demo\"\n");
    write_fixture(&dir, "src/lib.rs", "mod inner; pub use inner::run;");
    write_fixture(&dir, "src/inner.rs", "pub fn run() {}");
    write_fixture(&dir, "src/bin/demo.rs", "fn main() { run(); } fn run() {}");
    write_fixture(&dir, "src/bin/other/main.rs", "mod helper; fn main() {}");
    write_fixture(&dir, "src/bin/other/helper.rs", "fn helper() {}");
    for input in [dir.clone(), dir.join("src")] {
        let project = parse_project(&input).unwrap();
        assert_eq!(project.objects.len(), 1);
        assert!(project.objects.contains("run"));
        assert_eq!(project.binary_entry, None);
    }
}
#[test]
fn a_source_directory_input_preserves_its_library_reexports() {
    let dir = scratch("source-directory-facade");
    write_fixture(&dir, "Cargo.toml", "[lib]\npath = \"src/lib.rs\"\n");
    write_fixture(
        &dir,
        "src/lib.rs",
        "mod api; #[cfg(unix)] pub use api::value::Value as PublicValue;",
    );
    write_fixture(&dir, "src/api/mod.rs", "pub(crate) mod value;");
    write_fixture(&dir, "src/api/value.rs", "pub struct Value;");
    let project = parse_project(&dir.join("src")).unwrap();
    assert_eq!(project.root_exports.len(), 1);
    let export = &project.root_exports[0];
    assert_eq!(export.name, "PublicValue");
    assert_eq!(export.target, "Value");
    assert_eq!(export.gate.as_deref(), Some("unix"));
}
#[test]
fn imports_from_the_package_library_are_internal() {
    let dir = scratch("library-imports");
    write_fixture(
        &dir,
        "Cargo.toml",
        "[package]\nname = \"demo-app\"\n[lib]\nname = \"demo_api\"\npath = \"src/lib.rs\"\n[dependencies]\nother-dep = \"1\"\n",
    );
    write_fixture(
        &dir,
        "src/lib.rs",
        "extern crate self as demo_api; mod consumer; pub struct Value;",
    );
    write_fixture(
        &dir,
        "src/consumer.rs",
        "use demo_api::Value;
         fn from_library(_: Value, _: ::demo_api::Value, _: other_dep::External) {}",
    );
    for input in [&dir, &dir.join("src")] {
        let project = parse_project(input).unwrap();
        assert_eq!(project.manifest.lib_name.as_deref(), Some("demo_api"));
        assert!(project.qualifiers.contains("demo_api"));
        assert_eq!(project.root_exports[0].target, "Value");
        assert!(! project.external_objects.contains_key("Value"));
        assert_eq!(project.external_objects["External"].path, "other_dep::External");
        let user = project.objects.get("from_library").unwrap();
        assert!(user.dependencies.iter().any(| name | name == "Value"));
    }
}
#[test]
fn gates_are_recorded_per_object() {
    let dir = scratch("gates");
    write_fixture(&dir, "a.rs", "#[cfg(unix)] mod m { pub fn f() {} }\npub fn g() {}");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.gates["f"], "unix");
    assert!(! project.gates.contains_key("g"));
}
