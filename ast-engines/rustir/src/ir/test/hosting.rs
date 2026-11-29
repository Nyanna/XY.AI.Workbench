use super::*;

fn table(entries: &[(&str, ObjectKind, &str, &[&str])]) -> ObjectTable {
    let mut table = ObjectTable::new();
    for (name, kind, body, deps) in entries {
        table.insert(Object {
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

fn host_of<'a>(hosting: &'a Hosting, test: &str) -> Option<&'a str> {
    hosting.hosts.get(test).map(String::as_str)
}

#[test]
fn gates_requiring_test_are_recognized() {
    assert!(requires_test("test"));
    assert!(requires_test("all(unix, test)"));
    assert!(requires_test("all(any(a, b), all(feature = \"x,y\", test))"));
    assert!(!requires_test("any(test, unix)"));
    assert!(!requires_test("not(test)"));
    assert!(!requires_test("feature = \"test\""));
}

#[test]
fn test_attributes_are_recognized() {
    assert!(has_test_attribute("#[test]\nfn a() {}"));
    assert!(has_test_attribute("  #[tokio::test(flavor = \"multi_thread\")]\nasync fn a() {}"));
    assert!(!has_test_attribute("#[derive(Debug)]\nstruct A;"));
    assert!(!has_test_attribute("#[testing]\nfn a() {}"));
}

#[test]
fn a_test_is_hosted_by_the_object_it_depends_on() {
    let table = table(&[
        ("parse", ObjectKind::Function, "fn parse() {}", &[]),
        ("parses_input", ObjectKind::Function, "#[test]\nfn parses_input() {}", &["parse"]),
    ]);
    let hosting = host_tests(&table, &BTreeMap::new());
    assert_eq!(host_of(&hosting, "parses_input"), Some("parse"));
    assert!(hosting.edges.contains_key("parse"));
    assert!(!hosting.edges.contains_key("parses_input"));
}

#[test]
fn the_host_is_the_dependency_that_reaches_the_others() {
    let table = table(&[
        ("Base", ObjectKind::Struct, "struct Base;", &[]),
        ("Top", ObjectKind::Struct, "struct Top(Base);", &["Base"]),
        ("t", ObjectKind::Function, "#[test]\nfn t() {}", &["Base", "Top"]),
    ]);
    let hosting = host_tests(&table, &BTreeMap::new());
    assert_eq!(host_of(&hosting, "t"), Some("Top"));
    assert_eq!(hosting.edges["Top"], BTreeSet::from(["Base".to_string()]));
}

#[test]
fn unrelated_dependencies_are_linked_below_the_host() {
    let table = table(&[
        ("A", ObjectKind::Struct, "struct A;", &[]),
        ("B", ObjectKind::Struct, "struct B;", &[]),
        ("t", ObjectKind::Function, "#[test]\nfn t() {}", &["A", "B"]),
    ]);
    let hosting = host_tests(&table, &BTreeMap::new());
    assert_eq!(host_of(&hosting, "t"), Some("A"));
    assert_eq!(hosting.edges["A"], BTreeSet::from(["B".to_string()]));
    assert!(hosting.edges["B"].is_empty());
}

#[test]
fn helpers_and_their_tests_share_one_host() {
    let table = table(&[
        ("A", ObjectKind::Struct, "struct A;", &[]),
        ("B", ObjectKind::Struct, "struct B;", &[]),
        ("helper", ObjectKind::Function, "fn helper() {}", &["A"]),
        ("one", ObjectKind::Function, "#[test]\nfn one() {}", &["helper", "A"]),
        ("two", ObjectKind::Function, "#[test]\nfn two() {}", &["helper", "B"]),
    ]);
    let hosting = host_tests(&table, &gates(&[("helper", "test")]));
    assert_eq!(host_of(&hosting, "helper"), host_of(&hosting, "one"));
    assert_eq!(host_of(&hosting, "one"), host_of(&hosting, "two"));
    assert!(host_of(&hosting, "one").is_some());
}

#[test]
fn gated_objects_used_by_regular_code_are_not_tests() {
    let table = table(&[
        ("user", ObjectKind::Function, "fn user() {}", &["gated"]),
        ("gated", ObjectKind::Function, "fn gated() {}", &[]),
    ]);
    let hosting = host_tests(&table, &gates(&[("gated", "test")]));
    assert!(hosting.hosts.is_empty());
    assert!(hosting.edges.contains_key("gated"));
}

#[test]
fn tests_without_a_hostable_dependency_stay_regular_objects() {
    let table = table(&[("lonely", ObjectKind::Function, "#[test]\nfn lonely() {}", &[])]);
    let hosting = host_tests(&table, &BTreeMap::new());
    assert!(hosting.hosts.is_empty());
    assert!(hosting.edges.contains_key("lonely"));
}

#[test]
fn macros_are_never_hosts_but_stay_below_the_host() {
    let table = table(&[
        ("shout", ObjectKind::Macro, "macro_rules! shout {}", &[]),
        ("run", ObjectKind::Function, "fn run() {}", &[]),
        ("t", ObjectKind::Function, "#[test]\nfn t() {}", &["shout", "run"]),
    ]);
    let hosting = host_tests(&table, &BTreeMap::new());
    assert_eq!(host_of(&hosting, "t"), Some("run"));
    assert!(hosting.edges["run"].contains("shout"));
}
