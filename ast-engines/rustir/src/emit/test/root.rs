use super::*;
use crate::ir::{Object, ObjectTable};
use std::collections::BTreeMap;
use std::path::PathBuf;
fn declared(name: &str, module: &str, kind: ObjectKind, public: bool) -> Declared {
    Declared {
        name: name.into(),
        module: module.into(),
        kind,
        public,
        gate: None,
    }
}
fn layout_of(names: &[(&str, ObjectKind)]) -> Layout {
    let mut table = ObjectTable::new();
    for (name, kind) in names {
        table
            .insert(Object {
                name: name.to_string(),
                kind: *kind,
                body: String::new(),
                dependencies: Vec::new(),
            });
    }
    Layout::new(&table, &BTreeMap::new())
}
#[test]
fn package_name_prefers_the_manifest() {
    let mut project = Project::new(PathBuf::from("/work/Some Dir"));
    assert_eq!(package_name(& project), "some_dir");
    project.manifest.package = Some("demo-app".into());
    assert_eq!(package_name(& project), "demo_app");
}
#[test]
fn package_name_is_never_empty_or_numeric() {
    assert_eq!(package_name(& Project::new(PathBuf::from("/"))), "generated");
    assert_eq!(package_name(& Project::new(PathBuf::from("/1st"))), "p_1st");
}
#[test]
fn lib_adds_the_header_declarations_and_reexports_of_public_objects() {
    let layout = layout_of(
        &[
            ("Alpha", ObjectKind::Struct),
            ("run", ObjectKind::Function),
            ("shout", ObjectKind::Macro),
        ],
    );
    let text = lib_source(
        "#[macro_use]\npub(crate) mod a;\n",
        &[
            declared("Alpha", "a::alpha", ObjectKind::Struct, true),
            declared("run", "a::run", ObjectKind::Function, false),
            declared("shout", "a::shout", ObjectKind::Macro, true),
        ],
        &layout,
    );
    assert_eq!(
        text,
        "#![allow(unused_imports)]\n\n#[macro_use]\npub(crate) mod a;\n\npub use a::alpha::Alpha;\n"
    );
}
#[test]
fn reexports_skip_main_and_type_names_that_equal_a_module() {
    let layout = layout_of(
        &[
            ("foo", ObjectKind::TypeAlias),
            ("Foo", ObjectKind::Struct),
            ("main", ObjectKind::Function),
            ("b", ObjectKind::Struct),
        ],
    );
    let text = lib_source(
        "",
        &[
            declared("Foo", "a::foo", ObjectKind::Struct, true),
            declared("foo", "a::foo_type", ObjectKind::TypeAlias, true),
            declared("main", "a::main_", ObjectKind::Function, true),
            declared("b", "a::b_", ObjectKind::Struct, true),
        ],
        &layout,
    );
    assert!(text.contains("pub use a::foo::Foo;"));
    assert!(! text.contains("pub use a::foo_type::foo;"));
    assert!(! text.contains("pub use a::main_::main;"));
    assert!(! text.contains("pub use a::b_::b;"));
}
#[test]
fn main_source_imports_the_entry_point() {
    assert_eq!(main_source("demo", "a::main_"), "use demo::a::main_::main;\n");
}
#[test]
fn cargo_source_carries_edition_and_dependencies() {
    let mut project = Project::new(PathBuf::from("/p"));
    project.manifest.edition = Some("2018".into());
    project.manifest.dependencies = "[dependencies]\nsyn = \"2\"\n".into();
    let text = cargo_source(&project, "demo", false);
    assert!(text.starts_with(GENERATED_MARK));
    assert!(text.contains("name = \"demo\"") && text.contains("edition = \"2018\""));
    assert!(text.ends_with("\n[dependencies]\nsyn = \"2\"\n"));
    assert!(! text.contains("[[bin]]"));
}
#[test]
fn cargo_source_declares_the_binary_when_requested() {
    let text = cargo_source(&Project::new(PathBuf::from("/p")), "demo", true);
    assert!(text.contains("[[bin]]\nname = \"demo\"\npath = \"src/main.rs\""));
    assert!(text.contains("edition = \"2021\""));
    assert!(! text.contains("[dependencies]"));
}
#[test]
fn gates_precede_reexports() {
    let layout = layout_of(&[("Alpha", ObjectKind::Struct)]);
    let mut item = declared("Alpha", "a::alpha", ObjectKind::Struct, true);
    item.gate = Some("unix".into());
    assert_eq!(
        lib_source("pub mod a;\n", & [item], & layout),
        "#![allow(unused_imports)]\n\npub mod a;\n\n#[cfg(unix)]\npub use a::alpha::Alpha;\n"
    );
}
