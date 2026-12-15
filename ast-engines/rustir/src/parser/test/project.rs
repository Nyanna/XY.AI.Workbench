use super::*;
use crate::error::NameConflict;
use std::path::PathBuf;
use crate::ir::ObjectKind;
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("rustir-parser-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}
fn write(dir: &Path, relative: &str, text: &str) {
    let path = dir.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}
#[test]
fn missing_directory_is_not_found() {
    let dir = scratch("missing").join("absent");
    assert_eq!(parse_project(& dir), Err(Error::NotFound(dir.clone())));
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
    write(&dir, "a.rs", "pub struct Foo { b: Bar }");
    write(&dir, "sub/b.rs", "pub struct Bar; pub fn make() -> Foo { todo!() }");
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
    write(&dir, "a.rs", "pub struct Foo { v: Vec<String> }");
    let project = parse_project(&dir).unwrap();
    assert!(project.objects.get("Foo").unwrap().dependencies.is_empty());
}
#[test]
fn impl_blocks_become_objects_depending_on_their_type() {
    let dir = scratch("impls");
    write(&dir, "a.rs", "pub struct Foo; pub trait Contract {} pub struct Out;");
    write(&dir, "b.rs", "impl Contract for Foo { fn get(&self) -> Out { todo!() } }");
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
    write(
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
    write(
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
    write(&dir, "a.rs", "pub trait Loader {}");
    write(&dir, "b.rs", "impl Loader for Vec<u8> {}");
    let project = parse_project(&dir).unwrap();
    let block = project.objects.get("impl Loader for Vec<u8>").unwrap();
    assert_eq!(block.dependencies, vec!["Loader".to_string()]);
    assert_eq!(project.objects.get("Loader").unwrap().body, "pub trait Loader {}");
}
#[test]
fn impl_with_only_a_local_type_in_the_signature_depends_on_that_type() {
    let dir = scratch("signature-owner");
    write(&dir, "a.rs", "pub struct Config;");
    write(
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
    write(&dir, "a.rs", "pub struct Foo;");
    write(&dir, "b.rs", "impl Default for Vec<u8> {}");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.objects.get("Foo").unwrap().body, "pub struct Foo;");
    let block = project.objects.get("impl Default for Vec<u8>").unwrap();
    assert!(block.dependencies.is_empty());
}
#[test]
fn all_conflicts_are_reported_together() {
    let dir = scratch("conflicts");
    write(
        &dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nedition = \"2021\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[dependencies]\ncandle-core = \"1\"\nmemmap2 = \"1\"\n",
    );
    write(&dir, "src/lib.rs", "mod a; mod b; mod c;");
    write(&dir, "src/a.rs", "pub enum DType { F32 } pub fn twice() {}");
    write(&dir, "src/b.rs", "pub enum Advice { WillNeed } pub fn twice() {}");
    write(&dir, "src/c.rs", "mod adapter; mod mmap;");
    write(
        &dir,
        "src/c/adapter.rs",
        "use crate::a::DType; fn convert(d: candle_core::DType) -> DType { match d { candle_core::DType::F32 => DType::F32 } }",
    );
    write(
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
    assert_eq!(parse_project(& dir), Err(Error::NameConflicts(expected)));
}
#[test]
fn external_names_are_listed_once_without_external_conflicts() {
    let dir = scratch("external-names");
    write(&dir, "Cargo.toml", "[dependencies]\nfirst = \"1\"\nsecond = \"1\"\n");
    write(&dir, "a.rs", "use second::Kind; fn a(_: Kind, _: first::Kind) {}");
    write(&dir, "b.rs", "use first::Other; fn b() { Other(); }");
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
    write(&dir, "Cargo.toml", "[dependencies]\ndep = \"1\"\n");
    write(&dir, "a.rs", "struct DType; struct Make; struct Limit;");
    write(
        &dir,
        "b.rs",
        "use dep::{DType, Make, Limit}; fn f(_: DType) { Make(); let _ = Limit; }",
    );
    assert_eq!(
        parse_project(& dir), Err(Error::NameConflicts(vec![NameConflict { name : "DType"
        .into(), files : vec![dir.join("a.rs")], external_paths : vec!["dep::DType"
        .into()], }]))
    );
}
#[test]
fn test_items_take_part_in_name_conflicts() {
    let dir = scratch("tests");
    write(
        &dir,
        "a.rs",
        "pub fn shared() {}\n#[cfg(test)]\nmod tests { pub fn helper() {} }",
    );
    write(&dir, "test/a.rs", "pub fn shared() {}");
    write(&dir, "b.rs", "#[cfg(test)]\nmod tests { pub fn helper() {} }");
    let Err(Error::NameConflicts(conflicts)) = parse_project(&dir) else {
        panic!("expected name conflicts");
    };
    let names: Vec<&str> = conflicts.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["helper", "shared"]);
}
#[test]
fn invalid_syntax_is_a_parse_error() {
    let dir = scratch("syntax");
    write(&dir, "broken.rs", "fn {");
    assert!(matches!(parse_project(& dir), Err(Error::Parse { .. })));
}
#[test]
fn declared_modules_become_qualifiers() {
    let dir = scratch("internal");
    write(&dir, "lib.rs", "mod a; mod b;");
    write(&dir, "a.rs", "use crate::b::Bar;\npub fn f() -> Bar { todo!() }");
    write(&dir, "b.rs", "pub struct Bar;");
    let project = parse_project(&dir).unwrap();
    assert!(project.qualifiers.contains("a") && project.qualifiers.contains("b"));
}
#[test]
fn objects_of_gated_out_of_line_modules_inherit_the_gate() {
    let dir = scratch("gated-files");
    write(&dir, "lib.rs", "mod a;\npub fn plain() {}");
    write(
        &dir,
        "a.rs",
        "pub fn f() {}\n#[cfg(test)]\n#[path = \"test/a.rs\"]\nmod tests;",
    );
    write(&dir, "test/a.rs", "pub fn helper() {}\nimpl Foo { fn t(&self) {} }");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.gates.get("helper").map(String::as_str), Some("test"));
    assert_eq!(project.gates.get("impl Foo::t").map(String::as_str), Some("test"));
    assert!(! project.gates.contains_key("f"));
    assert!(! project.gates.contains_key("plain"));
}
#[test]
fn root_directory_name_is_a_qualifier_without_manifest() {
    let dir = scratch("root_name");
    write(&dir, "resident/lib.rs", "pub struct Bar;");
    let project = parse_project(&dir.join("resident")).unwrap();
    assert!(project.qualifiers.contains("resident"));
}
#[test]
fn root_directory_name_is_ignored_when_it_is_not_an_identifier() {
    let dir = scratch("root_name_invalid");
    write(&dir, "my-dir/lib.rs", "pub struct Bar;");
    let project = parse_project(&dir.join("my-dir")).unwrap();
    assert!(project.qualifiers.is_empty());
}
#[test]
fn manifest_provides_package_and_dependencies() {
    let dir = scratch("manifest");
    write(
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
    write(&dir, "Cargo.toml", "[lib]\npath = \".source/facade.rs\"\n");
    write(&dir, ".source/facade.rs", "pub fn main() {}");
    write(&dir, "examples/demo.rs", "fn main() {}");
    write(&dir, "tests/demo.rs", "fn main() {}");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.root_exports[0].target, "main");
    assert_eq!(project.binary_entry, None);
}
#[test]
fn gates_are_recorded_per_object() {
    let dir = scratch("gates");
    write(&dir, "a.rs", "#[cfg(unix)] mod m { pub fn f() {} }\npub fn g() {}");
    let project = parse_project(&dir).unwrap();
    assert_eq!(project.gates["f"], "unix");
    assert!(! project.gates.contains_key("g"));
}
