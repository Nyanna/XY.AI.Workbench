use super::*;
use crate::ir::RootExport;
fn table(entries: &[(&str, ObjectKind, &str, &[&str])]) -> ObjectTable {
    let mut table = ObjectTable::new();
    for (name, kind, body, deps) in entries {
        table
            .insert(Object {
                name: name.to_string(),
                kind: *kind,
                body: body.to_string(),
                dependencies: deps.iter().map(|dep| dep.to_string()).collect(),
            });
    }
    table
}
fn gates(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries.iter().map(|(name, gate)| (name.to_string(), gate.to_string())).collect()
}
fn group_of<'a>(hosting: &'a Hosting, test: &str) -> Option<&'a TestGroup> {
    hosting.groups.iter().find(|group| group.tests.contains(test))
}
fn names(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| item.to_string()).collect()
}
#[test]
fn gates_requiring_test_are_recognized() {
    assert!(requires_test("test"));
    assert!(requires_test("all(unix, test)"));
    assert!(requires_test("all(any(a, b), all(feature = \"x,y\", test))"));
    assert!(! requires_test("any(test, unix)"));
    assert!(! requires_test("not(test)"));
    assert!(! requires_test("feature = \"test\""));
}
#[test]
fn test_attributes_are_recognized() {
    assert!(has_test_attribute("#[test]\nfn a() {}"));
    assert!(
        has_test_attribute("  #[tokio::test(flavor = \"multi_thread\")]\nasync fn a() {}")
    );
    assert!(! has_test_attribute("#[derive(Debug)]\nstruct A;"));
    assert!(! has_test_attribute("#[testing]\nfn a() {}"));
}
#[test]
fn a_test_forms_a_group_with_the_objects_it_uses() {
    let table = table(
        &[
            ("parse", ObjectKind::Function, "fn parse() {}", &[]),
            (
                "parses_input",
                ObjectKind::Function,
                "#[test]\nfn parses_input() {}",
                &["parse"],
            ),
        ],
    );
    let hosting = host_tests(&table, &BTreeMap::new(), &BTreeSet::new());
    assert_eq!(hosting.groups.len(), 1);
    let group = group_of(&hosting, "parses_input").unwrap();
    assert_eq!(group.uses, names(& ["parse"]));
    assert!(hosting.edges.contains_key("parse"));
    assert!(! hosting.edges.contains_key("parses_input"));
}
#[test]
fn tests_using_the_same_object_stay_in_separate_groups() {
    let table = table(
        &[
            ("Base", ObjectKind::Struct, "struct Base;", &[]),
            ("one", ObjectKind::Function, "#[test]\nfn one() {}", &["Base"]),
            ("two", ObjectKind::Function, "#[test]\nfn two() {}", &["Base"]),
        ],
    );
    let hosting = host_tests(&table, &BTreeMap::new(), &BTreeSet::new());
    assert_eq!(hosting.groups.len(), 2);
    assert_ne!(group_of(& hosting, "one"), group_of(& hosting, "two"));
}
#[test]
fn unrelated_dependencies_stay_unlinked() {
    let table = table(
        &[
            ("A", ObjectKind::Struct, "struct A;", &[]),
            ("B", ObjectKind::Struct, "struct B;", &[]),
            ("t", ObjectKind::Function, "#[test]\nfn t() {}", &["A", "B"]),
        ],
    );
    let hosting = host_tests(&table, &BTreeMap::new(), &BTreeSet::new());
    assert_eq!(group_of(& hosting, "t").unwrap().uses, names(& ["A", "B"]));
    assert!(hosting.edges["A"].is_empty());
    assert!(hosting.edges["B"].is_empty());
}
#[test]
fn helpers_and_their_users_form_one_group() {
    let table = table(
        &[
            ("A", ObjectKind::Struct, "struct A;", &[]),
            ("B", ObjectKind::Struct, "struct B;", &[]),
            ("helper", ObjectKind::Function, "fn helper() {}", &["A"]),
            ("one", ObjectKind::Function, "#[test]\nfn one() {}", &["helper", "A"]),
            ("two", ObjectKind::Function, "#[test]\nfn two() {}", &["helper", "B"]),
        ],
    );
    let hosting = host_tests(&table, &gates(&[("helper", "test")]), &BTreeSet::new());
    assert_eq!(hosting.groups.len(), 1);
    let group = group_of(&hosting, "one").unwrap();
    assert_eq!(group.tests, names(& ["helper", "one", "two"]));
    assert_eq!(group.uses, names(& ["A", "B"]));
}
#[test]
fn gated_objects_used_by_regular_code_are_not_tests() {
    let table = table(
        &[
            ("user", ObjectKind::Function, "fn user() {}", &["gated"]),
            ("gated", ObjectKind::Function, "fn gated() {}", &[]),
        ],
    );
    let hosting = host_tests(&table, &gates(&[("gated", "test")]), &BTreeSet::new());
    assert!(hosting.groups.is_empty());
    assert!(hosting.edges.contains_key("gated"));
}
#[test]
fn tests_without_dependencies_still_form_a_group() {
    let table = table(
        &[("lonely", ObjectKind::Function, "#[test]\nfn lonely() {}", &[])],
    );
    let hosting = host_tests(&table, &BTreeMap::new(), &BTreeSet::new());
    assert!(group_of(& hosting, "lonely").unwrap().uses.is_empty());
    assert!(! hosting.edges.contains_key("lonely"));
}
#[test]
fn macro_uses_are_recorded_without_linking_them_to_other_objects() {
    let table = table(
        &[
            ("shout", ObjectKind::Macro, "macro_rules! shout {}", &[]),
            ("run", ObjectKind::Function, "fn run() {}", &[]),
            ("t", ObjectKind::Function, "#[test]\nfn t() {}", &["shout", "run"]),
        ],
    );
    let hosting = host_tests(&table, &BTreeMap::new(), &BTreeSet::new());
    assert_eq!(group_of(& hosting, "t").unwrap().uses, names(& ["run", "shout"]));
    assert!(hosting.edges["run"].is_empty());
}
#[test]
fn test_only_dependencies_follow_cycles_and_exclude_shared_and_unused_objects() {
    let mut project = Project::new(Default::default());
    project.objects = table(
        &[
            (
                "test_case",
                ObjectKind::Function,
                "#[test]\nfn test_case() {}",
                &["gated", "zed", "shared"],
            ),
            ("gated", ObjectKind::Function, "fn gated() {}", &["alpha"]),
            ("zed", ObjectKind::Function, "fn zed() {}", &["alpha"]),
            ("alpha", ObjectKind::Function, "fn alpha() {}", &["zed", "external::call"]),
            ("regular", ObjectKind::Function, "fn regular() {}", &["relay"]),
            ("relay", ObjectKind::Function, "fn relay() {}", &["shared"]),
            ("shared", ObjectKind::Function, "fn shared() {}", &["common"]),
            ("common", ObjectKind::Function, "fn common() {}", &[]),
            ("unused", ObjectKind::Function, "fn unused() {}", &["unused"]),
        ],
    );
    project.gates = gates(&[("gated", "all(test, unix)")]);
    assert_eq!(
        test_only_dependencies(& project).into_iter().collect::< Vec < _ >> (), ["alpha",
        "zed"]
    );
}
#[test]
fn entry_and_exports_respect_their_roles_in_test_reachability() {
    let mut project = Project::new(Default::default());
    project.objects = table(
        &[
            (
                "test_case",
                ObjectKind::Function,
                "#[test]\nfn test_case() {}",
                &["main", "api", "test_macro"],
            ),
            ("main", ObjectKind::Function, "fn main() {}", &["entry_dep"]),
            ("entry_dep", ObjectKind::Function, "fn entry_dep() {}", &[]),
            ("api", ObjectKind::Function, "fn api() {}", &["api_dep"]),
            ("api_dep", ObjectKind::Function, "fn api_dep() {}", &[]),
            (
                "test_macro",
                ObjectKind::Macro,
                "macro_rules! test_macro {}",
                &["macro_dep"],
            ),
            ("macro_dep", ObjectKind::Function, "fn macro_dep() {}", &[]),
            (
                "exported_for_tests",
                ObjectKind::Function,
                "fn exported_for_tests() {}",
                &[],
            ),
        ],
    );
    project.binary_entry = Some("main".into());
    project.gates = gates(&[("test_macro", "test")]);
    project.root_exports = vec![
        RootExport { name : "api".into(), target : "api".into(), gate : None },
        RootExport { name : "alias".into(), target : "exported_for_tests".into(), gate :
        Some("test".into()) },
    ];
    assert_eq!(
        test_only_dependencies(& project).into_iter().collect::< Vec < _ >> (),
        ["exported_for_tests", "macro_dep"]
    );
}
