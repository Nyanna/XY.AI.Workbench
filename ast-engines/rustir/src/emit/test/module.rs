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
fn only_the_entry_is_reported_public() {
    let objects = vec![object("Alpha", ObjectKind::Struct, "pub struct Alpha;", & [])];
    assert!(! render_one(objects.clone(), "Alpha", false).public);
    assert!(render_one(objects, "Alpha", true).public);
}
#[test]
fn member_visibility_follows_incoming_edges_only() {
    let objects = vec![
        object("Foo", ObjectKind::Struct, "pub struct Foo;", & []),
        object("impl Foo::used", ObjectKind::Function,
        "impl Foo {\n    pub fn used() {}\n}", & ["Foo"]), object("impl Foo::idle",
        ObjectKind::Function, "impl Foo {\n    pub fn idle() {}\n}", & ["Foo"]),
        object("user", ObjectKind::Function, "fn user() {}", & ["impl Foo::used"]),
    ];
    let used = render_one(objects.clone(), "impl Foo::used", false).text;
    let idle = render_one(objects, "impl Foo::idle", false).text;
    assert!(used.contains("    pub(crate) fn used() {}"));
    assert!(idle.contains("    fn idle() {}") && ! idle.contains("pub"));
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
            .insert(object("check", ObjectKind::Function, &body, &[import, "channel"]));
        project
            .objects
            .insert(
                object(
                    "channel",
                    ObjectKind::Function,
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
fn test_modules_import_their_own_dependencies() {
    let (project, layout, incoming) = hosted();
    let parses = project.objects.get("parses").unwrap();
    let rendered = module_source(&project, &layout, &incoming, parses, false);
    assert_eq!(
        rendered.text,
        "use crate::a::parse::parse;\n\n#[test]\nfn parses() { parse(); }\n"
    );
}
#[test]
fn test_declarations_list_one_module_per_test() {
    let (project, layout, _) = hosted();
    assert_eq!(
        test_declarations(& project, & layout, "a::parse").unwrap(),
        "#[path = \"parse/parses.rs\"]\npub(crate) mod parses;\n"
    );
}
#[test]
fn modules_without_tests_have_no_test_declarations() {
    let (project, layout, _) = hosted();
    assert_eq!(test_declarations(& project, & layout, "a::other"), None);
}
#[test]
fn test_gates_beyond_the_test_cfg_are_kept() {
    let (mut project, _, _) = hosted();
    project.gates.insert("parses".into(), "all(test, unix)".into());
    let layout = Layout::new(&project.objects, &project.gates);
    let text = test_declarations(&project, &layout, "a::parse").unwrap();
    assert!(text.starts_with("#[cfg(all(test, unix))]\n#[path = "));
}
#[test]
fn tests_of_one_host_keep_their_own_imports() {
    let mut project = Project::new(PathBuf::from("/p"));
    for name in ["parse", "Index"] {
        project.objects.insert(object(name, ObjectKind::Trait, "trait X {}", &[]));
    }
    for (name, extra) in [("one", "std::ops::Index"), ("two", "Index")] {
        let body = format!("#[test]\nfn {name}() {{}}");
        let deps = ["parse", extra];
        project.objects.insert(object(name, ObjectKind::Function, &body, &deps));
    }
    let layout = Layout::new(&project.objects, &project.gates);
    let incoming = dependents(&project.objects);
    let render = |name: &str| {
        let test = project.objects.get(name).unwrap();
        module_source(&project, &layout, &incoming, test, false).text
    };
    let (one, two) = (render("one"), render("two"));
    assert!(one.contains("use std::ops::Index;"), "{one}");
    assert!(! one.contains("::index::Index;"), "{one}");
    assert!(two.contains("::Index;"), "{two}");
    assert!(! two.contains("std::ops"), "{two}");
}
#[test]
fn paths_to_hosted_helpers_point_into_the_test_modules() {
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
    let test = project.objects.get("t").unwrap();
    let text = module_source(&project, &layout, &incoming, test, false).text;
    assert!(
        text.contains("fn t() { crate::a::parse::tests::helper::helper(); }"), "{text}"
    );
}
