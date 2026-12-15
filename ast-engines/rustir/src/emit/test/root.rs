use super::*;
use crate::ir::{Object, ObjectTable};
use std::collections::BTreeMap;
use std::path::PathBuf;
use crate::ir::ObjectKind::{Function, Struct};
fn export(name: &str, target: &str, gate: Option<&str>) -> RootExport {
    RootExport {
        name: name.into(),
        target: target.into(),
        gate: gate.map(String::from),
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
#[test]
fn unresolved_export_targets_are_errors() {
    let layout = layout_of(&[]);
    let mut project = Project::new("demo".into());
    project.root_exports.push(export("Alias", "Missing", None));
    assert_eq!(
        lib_source("", & project, & layout), Err(Error::InvalidExport { name : "Alias"
        .into(), target : "Missing".into() })
    );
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
fn target_and_export_gates_are_combined() {
    let layout = layout_of(&[("Alpha", Struct)]);
    let mut project = Project::new("demo".into());
    project.gates.insert("Alpha".into(), "unix".into());
    project.root_exports.push(export("Alpha", "Alpha", Some("feature = \"api\"")));
    let text = lib_source("", &project, &layout).unwrap();
    assert!(
        text
        .contains("#[cfg(all(unix, feature = \"api\"))]\npub use crate::a::alpha::Alpha;")
    );
}
