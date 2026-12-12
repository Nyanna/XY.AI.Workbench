use super::*;
use std::path::PathBuf;
fn object(name: &str, kind: ObjectKind, body: &str, dependencies: &[&str]) -> Object {
    Object {
        name: name.into(),
        kind,
        body: body.into(),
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
fn pair() -> Vec<Object> {
    vec![
        object("run", ObjectKind::Function, "pub fn run() { limit(); }", & ["limit"]),
        object("limit", ObjectKind::Function, "fn limit() {}", & []),
    ]
}
fn folded_names(folded: &Folded) -> Vec<String> {
    folded.project.objects.iter().map(|object| object.name.clone()).collect()
}
fn fold_default(project: &Project) -> Folded {
    fold_small(project, FOLD_BELOW_LINES)
}
#[test]
fn the_limit_decides_which_objects_are_merged() {
    let long = format!("{}fn limit() {{}}", "//\n".repeat(FOLD_BELOW_LINES));
    let with = |body: &str, below: usize| {
        let mut objects = pair();
        objects[1].body = body.to_string();
        fold_small(&project(objects), below).hosts.len()
    };
    assert_eq!(with(& long, FOLD_BELOW_LINES), 0);
    assert_eq!(with(& long, FOLD_BELOW_LINES + 2), 1);
    assert_eq!(with("fn limit() {}", 0), 0);
    assert_eq!(with("fn limit() {}", 1), 0);
    assert_eq!(with("fn limit() {}", 2), 1);
}
#[test]
fn small_exclusive_objects_are_merged_into_their_user() {
    let folded = fold_default(&project(pair()));
    assert_eq!(folded.hosts, BTreeMap::from([("limit".to_string(), "run".to_string())]));
    assert_eq!(folded_names(& folded), ["run"]);
    let run = folded.project.objects.get("run").unwrap();
    assert_eq!(run.body, "pub fn run() { limit(); }\n\nfn limit() {}");
    assert!(run.dependencies.is_empty());
}
#[test]
fn members_and_impl_blocks_stay_separate() {
    let mut project = project(
        vec![
            object("run", ObjectKind::Function, "pub fn run() { Foo::size(); }", &
            ["impl Foo::size"]), object("Foo", ObjectKind::Struct, "pub struct Foo;", &
            []), object("impl Foo::size", ObjectKind::Function,
            "impl Foo {\n    fn size() {}\n}", & ["Foo"]), object("impl Tr for Foo",
            ObjectKind::Impl, "impl Tr for Foo {}", & ["Foo"]),
        ],
    );
    project.members.insert("impl Foo::size".into(), "impl Foo".into());
    let folded = fold_default(&project);
    assert!(! folded.hosts.contains_key("impl Foo::size"));
    assert!(! folded.hosts.contains_key("impl Tr for Foo"));
}
#[test]
fn objects_with_several_users_stay_separate() {
    let mut objects = pair();
    objects
        .push(
            object("walk", ObjectKind::Function, "fn walk() { limit(); }", &["limit"]),
        );
    let folded = fold_default(&project(objects));
    assert!(folded.hosts.is_empty());
    assert_eq!(folded.project.objects.len(), 3);
}
#[test]
fn objects_of_ten_lines_or_more_stay_separate() {
    let long = format!("{}fn limit() {{}}", "//\n".repeat(FOLD_BELOW_LINES - 1));
    let nine = format!("{}fn limit() {{}}", "//\n".repeat(FOLD_BELOW_LINES - 2));
    let with = |body: &str| {
        let mut objects = pair();
        objects[1].body = body.to_string();
        fold_default(&project(objects)).hosts.len()
    };
    assert_eq!(with(& long), 0);
    assert_eq!(with(& nine), 1);
}
#[test]
fn public_objects_stay_separate() {
    let mut objects = pair();
    objects[1].body = "pub fn limit() {}".into();
    assert!(fold_default(& project(objects)).hosts.is_empty());
}
#[test]
fn export_targets_stay_separate_without_source_visibility() {
    let mut project = project(pair());
    let target = fold_default(&project).hosts.keys().next().unwrap().clone();
    project
        .root_exports
        .push(crate::ir::RootExport {
            name: "Alias".into(),
            target,
            gate: None,
        });
    assert!(fold_default(& project).hosts.is_empty());
}
fn stays_separate(candidate: Object, gate: Option<&str>) {
    let name = candidate.name.clone();
    let user = object("run", ObjectKind::Function, "pub fn run() {}", &[&name]);
    let mut project = project(vec![user, candidate]);
    if let Some(gate) = gate {
        project.gates.insert(name, gate.into());
    }
    assert!(fold_default(& project).hosts.is_empty());
}
#[test]
fn macros_stay_separate() {
    stays_separate(
        object("limit", ObjectKind::Macro, "macro_rules! limit {}", &[]),
        None,
    );
}
#[test]
fn the_entry_point_stays_separate() {
    let mut project = project(
        vec![
            object("run", ObjectKind::Function, "pub fn run() {}", & ["main"]),
            object("main", ObjectKind::Function, "fn main() {}", & [])
        ],
    );
    project.binary_entry = Some("main".into());
    assert!(fold_default(& project).hosts.is_empty());
}
#[test]
fn gated_objects_stay_separate() {
    stays_separate(
        object("limit", ObjectKind::Function, "fn limit() {}", &[]),
        Some("unix"),
    );
}
#[test]
fn macros_never_host_other_objects() {
    let folded = fold_default(
        &project(
            vec![
                object("shout", ObjectKind::Macro, "macro_rules! shout {}", & ["limit"]),
                object("limit", ObjectKind::Function, "fn limit() {}", & []),
            ],
        ),
    );
    assert!(folded.hosts.is_empty());
}
#[test]
fn tests_are_neither_merged_nor_hosts() {
    let folded = fold_default(
        &project(
            vec![
                object("check", ObjectKind::Function, "#[test]\nfn check() { limit(); }",
                & ["limit"]), object("limit", ObjectKind::Function, "fn limit() {}", &
                []),
            ],
        ),
    );
    assert!(folded.hosts.is_empty());
}
#[test]
fn alias_targets_stay_separate() {
    let mut project = project(pair());
    project
        .aliases
        .insert(
            "run".into(),
            BTreeMap::from([("other".to_string(), "limit".to_string())]),
        );
    assert!(fold_default(& project).hosts.is_empty());
}
#[test]
fn chains_are_merged_into_the_last_user() {
    let folded = fold_default(
        &project(
            vec![
                object("alpha", ObjectKind::Function, "pub fn alpha() { beta(); }", &
                ["beta"]), object("beta", ObjectKind::Function, "fn beta() { gamma(); }",
                & ["gamma"]), object("gamma", ObjectKind::Function, "fn gamma() {}", &
                []),
            ],
        ),
    );
    assert_eq!(folded.hosts["gamma"], "alpha");
    assert_eq!(folded.hosts["beta"], "alpha");
    let alpha = folded.project.objects.get("alpha").unwrap();
    assert_eq!(
        alpha.body,
        "pub fn alpha() { beta(); }\n\nfn beta() { gamma(); }\n\nfn gamma() {}"
    );
    assert!(alpha.dependencies.is_empty());
}
#[test]
fn objects_that_only_use_each_other_keep_one_module() {
    let folded = fold_default(
        &project(
            vec![
                object("ping", ObjectKind::Function, "fn ping() { pong(); }", &
                ["pong"]), object("pong", ObjectKind::Function, "fn pong() { ping(); }",
                & ["ping"]),
            ],
        ),
    );
    assert_eq!(folded.project.objects.len(), 1);
    assert_eq!(folded.hosts.len(), 1);
}
#[test]
fn dependencies_of_merged_objects_move_to_their_user() {
    let folded = fold_default(
        &project(
            vec![
                object("run", ObjectKind::Function, "pub fn run() { limit(); }", &
                ["limit", "std::fmt"]), object("limit", ObjectKind::Function,
                "fn limit() { base(); }", & ["base", "std::fmt"]), object("base",
                ObjectKind::Function, "pub fn base() {}", & []),
            ],
        ),
    );
    let run = folded.project.objects.get("run").unwrap();
    assert_eq!(run.dependencies, ["base", "std::fmt"]);
}
#[test]
fn imports_that_clash_with_merged_names_prevent_the_merge() {
    let folded = fold_default(
        &project(
            vec![
                object("run", ObjectKind::Function, "pub fn run() -> Result {}", &
                ["Result", "std::fmt::Result"],), object("Result", ObjectKind::TypeAlias,
                "type Result = u8;", & []),
            ],
        ),
    );
    assert!(folded.hosts.is_empty());
    assert_eq!(folded.project.objects.len(), 2);
}
