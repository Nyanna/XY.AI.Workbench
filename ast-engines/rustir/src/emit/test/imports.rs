use super::*;
use crate::ir::ObjectKind;
use std::path::PathBuf;
use crate::ir::ObjectKind::Struct;
fn object(name: &str, kind: ObjectKind, dependencies: &[&str]) -> Object {
    Object {
        name: name.into(),
        kind,
        body: String::new(),
        dependencies: dependencies.iter().map(|d| d.to_string()).collect(),
    }
}
fn project(objects: Vec<Object>) -> Project {
    let mut project = Project::new(PathBuf::from("/p"));
    for object in objects {
        project.objects.insert(object);
    }
    project
}
fn block(project: &Project, name: &str) -> String {
    let layout = Layout::new(&project.objects, &project.gates);
    use_block(project, &layout, project.objects.get(name).unwrap()).0
}
#[test]
fn local_names_follow_aliases_and_skip_globs() {
    assert_eq!(local_name("std::fmt::Display"), Some("Display"));
    assert_eq!(local_name("std::io::Result as IoResult"), Some("IoResult"));
    assert_eq!(local_name("std::fmt::Write as _"), None);
    assert_eq!(local_name("std::io::prelude::*"), None);
}
#[test]
fn internal_dependencies_become_module_imports() {
    let project = project(
        vec![
            object("Alpha", ObjectKind::Struct, & ["Beta", "Gamma"]), object("Beta",
            ObjectKind::Struct, & []), object("Gamma", ObjectKind::Function, & []),
        ],
    );
    assert_eq!(
        block(& project, "Alpha"),
        "use crate::a::alpha::a::beta::Beta;\nuse crate::a::alpha::a::gamma::Gamma;\n\n"
    );
}
#[test]
fn self_and_macro_dependencies_are_skipped() {
    let project = project(
        vec![
            object("Alpha", ObjectKind::Struct, & ["Alpha", "shout"]), object("shout",
            ObjectKind::Macro, & []),
        ],
    );
    assert_eq!(block(& project, "Alpha"), "");
}
#[test]
fn external_dependencies_become_imports() {
    let project = project(
        vec![object("Alpha", ObjectKind::Struct, & ["std::fmt::Display", "Unknown"])],
    );
    assert_eq!(block(& project, "Alpha"), "use std::fmt::Display;\n\n");
}
#[test]
fn members_and_impl_objects_are_never_imported() {
    let mut project = project(
        vec![
            object("Alpha", ObjectKind::Struct, & ["impl Alpha::new",
            "impl Tr for Alpha", "Beta"],), object("impl Alpha::new",
            ObjectKind::Function, & []), object("impl Tr for Alpha", ObjectKind::Impl, &
            []), object("Beta", ObjectKind::Struct, & []),
        ],
    );
    project.members.insert("impl Alpha::new".into(), "impl Alpha".into());
    assert_eq!(block(& project, "Alpha"), "use crate::a::alpha::a::beta::Beta;\n\n");
}
#[test]
fn local_paths_outside_the_project_are_not_imported() {
    let project = project(
        vec![object("Alpha", ObjectKind::Struct, & ["crate::other::Thing"])],
    );
    assert_eq!(block(& project, "Alpha"), "");
}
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
#[test]
fn internal_names_win_over_external_imports() {
    let project = project(
        vec![
            object("Alpha", ObjectKind::Struct, & ["Result", "std::fmt::Result",
            "std::fmt::Write"]), object("Result", ObjectKind::TypeAlias, & [])
        ],
    );
    assert_eq!(
        block(& project, "Alpha"),
        "use crate::a::alpha::a::result::Result;\nuse std::fmt::Write;\n\n"
    );
}
#[test]
fn an_import_named_like_the_object_itself_is_dropped() {
    let project = project(vec![object("Alpha", ObjectKind::Struct, & ["other::Alpha"])]);
    assert_eq!(block(& project, "Alpha"), "");
}
#[test]
fn gated_dependencies_carry_their_gate() {
    let mut project = project(
        vec![
            object("Alpha", ObjectKind::Struct, & ["Beta", "Gamma"]), object("Beta",
            ObjectKind::Struct, & []), object("Gamma", ObjectKind::Function, & []),
        ],
    );
    project.gates.insert("Beta".into(), "unix".into());
    assert_eq!(
        block(& project, "Alpha"),
        "#[cfg(unix)]\nuse crate::a::alpha::a::beta::Beta;\nuse crate::a::alpha::a::gamma::Gamma;\n\n"
    );
}
fn with_alias(project: &mut Project, owner: &str, alias: &str, target: &str) {
    project
        .aliases
        .entry(owner.to_string())
        .or_default()
        .insert(alias.to_string(), target.to_string());
}
#[test]
fn aliases_import_their_target_under_the_alias() {
    let mut project = project(
        vec![
            object("Alpha", ObjectKind::Struct, & ["Beta"]), object("Beta",
            ObjectKind::Struct, & []),
        ],
    );
    with_alias(&mut project, "Alpha", "Class", "Beta");
    assert_eq!(
        block(& project, "Alpha"), "use crate::a::alpha::a::beta::Beta as Class;\n\n"
    );
}
#[test]
fn aliased_targets_keep_the_plain_import_when_the_body_names_them() {
    let mut alpha = object("Alpha", Struct, &["Beta"]);
    alpha.body = "fn x(_: Beta, _: Class) {}".to_string();
    let mut project = project(vec![alpha, object("Beta", ObjectKind::Struct, & [])]);
    with_alias(&mut project, "Alpha", "Class", "Beta");
    assert_eq!(
        block(& project, "Alpha"),
        "use crate::a::alpha::a::beta::Beta;\nuse crate::a::alpha::a::beta::Beta as Class;\n\n"
    );
}
#[test]
fn gated_alias_targets_carry_their_gate() {
    let mut project = project(
        vec![
            object("Alpha", ObjectKind::Struct, & ["Beta"]), object("Beta",
            ObjectKind::Struct, & []),
        ],
    );
    project.gates.insert("Beta".into(), "unix".into());
    with_alias(&mut project, "Alpha", "Class", "Beta");
    assert_eq!(
        block(& project, "Alpha"),
        "#[cfg(unix)]\nuse crate::a::alpha::a::beta::Beta as Class;\n\n"
    );
}
