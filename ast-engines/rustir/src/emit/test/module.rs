use super::*;
use crate::ir::{dependents, ObjectKind};
use std::path::PathBuf;
fn object(name: &str, kind: ObjectKind, body: &str, dependencies: &[&str]) -> Object {
    Object {
        name: name.into(),
        kind,
        body: body.into(),
        dependencies: dependencies.iter().map(|d| d.to_string()).collect(),
    }
}
fn render_one(objects: Vec<Object>, name: &str, entry: bool) -> ModuleSource {
    let mut project = Project::new(PathBuf::from("/p"));
    for object in objects {
        project.objects.insert(object);
    }
    if let Some(alpha) = project.objects.get("Alpha") {
        let mut dependencies = alpha.dependencies.clone();
        dependencies.push("std::fmt".into());
        project.objects.set_dependencies("Alpha", dependencies);
    }
    project.qualifiers.insert("ir".into());
    let layout = Layout::new(&project.objects, &project.gates);
    let incoming = dependents(&project.objects);
    let target = project.objects.get(name).unwrap().clone();
    module_source(&project, &layout, &incoming, &target, entry)
}
fn pair() -> Vec<Object> {
    vec![
        object("Alpha", ObjectKind::Struct, "struct Alpha { b: Beta }", & ["Beta"]),
        object("Beta", ObjectKind::Struct, "struct Beta { n: u8 }", & []),
    ]
}
#[test]
fn dependents_make_an_object_crate_visible() {
    let beta = render_one(pair(), "Beta", false);
    assert_eq!(beta.text, "pub(crate) struct Beta { pub(crate) n: u8 }\n");
    assert!(! beta.public);
}
#[test]
fn objects_without_dependents_keep_their_visibility() {
    let alpha = render_one(pair(), "Alpha", false);
    assert_eq!(
        alpha.text,
        "use crate::a::alpha::a::beta::Beta;\nuse std::fmt;\n\nstruct Alpha { b: Beta }\n"
    );
}
#[test]
fn public_objects_are_reported_public() {
    let objects = vec![object("Alpha", ObjectKind::Struct, "pub struct Alpha;", & [])];
    assert!(render_one(objects, "Alpha", false).public);
}
#[test]
fn the_entry_object_is_made_public() {
    let objects = vec![object("main", ObjectKind::Function, "fn main() {}", & [])];
    let rendered = render_one(objects, "main", true);
    assert_eq!(rendered.text, "pub fn main() {}\n");
    assert!(rendered.public);
}
#[test]
fn paths_into_the_original_tree_are_rewritten() {
    let objects = vec![
        object("Alpha", ObjectKind::Function,
        "fn alpha() -> crate::ir::Beta { todo!() }", & ["Beta"]), object("Beta",
        ObjectKind::Struct, "struct Beta;", & []),
    ];
    let alpha = render_one(objects, "Alpha", false);
    assert!(alpha.text.contains("-> crate::a::alpha::a::beta::Beta {"));
}
#[test]
fn unparsable_bodies_are_written_unchanged() {
    let objects = vec![object("Alpha", ObjectKind::Struct, "struct {", & [])];
    let rendered = render_one(objects, "Alpha", false);
    assert_eq!(rendered.text, "use std::fmt;\n\nstruct {\n");
    assert!(! rendered.public);
}
fn hosted() -> (Project, Layout, BTreeMap<String, BTreeSet<String>>) {
    let mut project = Project::new(PathBuf::from("/p"));
    project.objects.insert(object("parse", ObjectKind::Function, "fn parse() {}", &[]));
    project
        .objects
        .insert(
            object(
                "parses",
                ObjectKind::Function,
                "#[test]\nfn parses() { parse(); }",
                &["parse"],
            ),
        );
    let layout = Layout::new(&project.objects, &project.gates);
    let incoming = dependents(&project.objects);
    (project, layout, incoming)
}
#[test]
fn modules_with_hosted_tests_end_with_the_test_block() {
    let (project, layout, incoming) = hosted();
    let parse = project.objects.get("parse").unwrap();
    let rendered = module_source(&project, &layout, &incoming, parse, false);
    assert_eq!(
        rendered.text,
        "pub(crate) fn parse() {}\n\n#[cfg(test)]\n#[path = \"test/parse.rs\"]\nmod tests;\n"
    );
}
#[test]
fn modules_without_hosted_tests_have_no_test_block() {
    let rendered = render_one(pair(), "Beta", false);
    assert!(! rendered.text.contains("mod tests;"));
}
#[test]
fn test_files_import_the_dependencies_of_their_tests() {
    let (project, layout, incoming) = hosted();
    assert_eq!(
        test_source(& project, & layout, & incoming, "a::parse").unwrap(),
        "use super::*;\nuse crate::a::parse::parse;\n\n#[test]\nfn parses() { parse(); }\n"
    );
}
#[test]
fn modules_without_tests_have_no_test_file() {
    let (project, layout, incoming) = hosted();
    assert_eq!(test_source(& project, & layout, & incoming, "a::other"), None);
}
#[test]
fn test_gates_beyond_the_test_cfg_are_kept() {
    let (mut project, _, _) = hosted();
    project.gates.insert("parses".into(), "all(test, unix)".into());
    let layout = Layout::new(&project.objects, &project.gates);
    let incoming = dependents(&project.objects);
    let text = test_source(&project, &layout, &incoming, "a::parse").unwrap();
    assert!(text.contains("\n#[cfg(all(test, unix))]\n#[test]\nfn parses()"));
}
fn hosted_with(tests: &[(&str, &str, &[&str])]) -> String {
    let mut project = Project::new(PathBuf::from("/p"));
    project.objects.insert(object("parse", ObjectKind::Function, "fn parse() {}", &[]));
    for (name, body, deps) in tests {
        let mut all = vec!["parse"];
        all.extend(deps.iter());
        project.objects.insert(object(name, ObjectKind::Function, body, &all));
    }
    let layout = Layout::new(&project.objects, &project.gates);
    let incoming = dependents(&project.objects);
    test_source(&project, &layout, &incoming, "a::parse").unwrap()
}
#[test]
fn imports_named_test_never_shadow_the_test_attribute() {
    let text = hosted_with(
        &[("t", "#[tokio::test]\nasync fn t() {}", &["tokio::test"])],
    );
    assert!(! text.contains("use tokio::test;"));
    assert!(text.contains("#[tokio::test]"));
}
#[test]
fn conflicting_imports_move_into_the_function_that_needs_them() {
    let text = hosted_with(
        &[
            ("one", "#[test]\nfn one() {}", &["std::fmt::Result"]),
            ("two", "#[test]\nfn two() {}", &["std::io::Result"]),
        ],
    );
    assert!(text.contains("\nuse std::fmt::Result;\n"));
    assert!(! text.contains("\nuse std::io::Result;\n"));
    assert!(text.contains("fn two() {\n    use std::io::Result;\n}"));
}
#[test]
fn identical_imports_are_shared() {
    let text = hosted_with(
        &[
            ("one", "#[test]\nfn one() {}", &["std::fmt::Result"]),
            ("two", "#[test]\nfn two() {}", &["std::fmt::Result"]),
        ],
    );
    assert_eq!(text.matches("use std::fmt::Result;").count(), 1);
}
#[test]
fn internal_imports_win_the_shared_header_over_external_ones() {
    let mut project = Project::new(PathBuf::from("/p"));
    for name in ["parse", "Index"] {
        project.objects.insert(object(name, ObjectKind::Trait, "trait X {}", &[]));
    }
    project
        .objects
        .insert(object("helper", ObjectKind::Function, "fn helper() {}", &[]));
    project.gates.insert("helper".into(), "test".into());
    for (name, extra) in [("one", "std::ops::Index"), ("two", "Index")] {
        let body = format!("#[test]\nfn {name}() {{}}");
        let deps = ["helper", "parse", extra];
        project.objects.insert(object(name, ObjectKind::Function, &body, &deps));
    }
    let layout = Layout::new(&project.objects, &project.gates);
    let incoming = dependents(&project.objects);
    let module = ["parse", "Index"]
        .iter()
        .filter_map(|name| layout.module(name))
        .find(|module| !layout.tests_in(module).is_empty())
        .unwrap()
        .to_string();
    let text = test_source(&project, &layout, &incoming, &module).unwrap();
    assert!(text.contains("use crate::") && text.contains("::Index;\n"), "{text}");
    assert!(! text.contains("\nuse std::ops::Index;"), "{text}");
    assert!(text.contains("fn one() {\n    use std::ops::Index;\n}"), "{text}");
}
#[test]
fn paths_to_hosted_helpers_become_plain_names() {
    let mut project = Project::new(PathBuf::from("/p"));
    project.objects.insert(object("parse", ObjectKind::Function, "fn parse() {}", &[]));
    project
        .objects
        .insert(object("helper", ObjectKind::Function, "fn helper() {}", &["parse"]));
    project
        .objects
        .insert(
            object(
                "t",
                ObjectKind::Function,
                "#[test]\nfn t() { crate::fixture::helper(); }",
                &["helper"],
            ),
        );
    project.gates.insert("helper".into(), "test".into());
    project.qualifiers.insert("fixture".into());
    let layout = Layout::new(&project.objects, &project.gates);
    let incoming = dependents(&project.objects);
    let text = test_source(&project, &layout, &incoming, "a::parse").unwrap();
    assert!(text.contains("fn t() { helper(); }"), "{text}");
}
