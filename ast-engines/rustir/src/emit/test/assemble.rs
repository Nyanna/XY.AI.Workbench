use super::*;
use std::path::PathBuf;
use crate::ir::ObjectKind::Function;
use syn::parse_file;
fn object(name: &str, kind: ObjectKind, body: &str, dependencies: &[&str]) -> Object {
    Object {
        name: name.into(),
        kind,
        body: body.into(),
        dependencies: strings(dependencies),
    }
}
fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}
fn project(objects: Vec<Object>, members: &[(&str, &str)]) -> Project {
    let mut project = Project::new(PathBuf::from("/p"));
    for object in objects {
        project.objects.insert(object);
    }
    for (member, owner) in members {
        project.members.insert(member.to_string(), owner.to_string());
    }
    project
}
fn inherent() -> Project {
    project(
        vec![
            object("Foo", ObjectKind::Struct, "struct Foo;", & []), object("Other",
            ObjectKind::Struct, "struct Other;", & []), object("impl Foo",
            ObjectKind::Impl, "impl Foo {}", & ["Foo"]), object("impl Foo::a",
            ObjectKind::Function, "impl Foo {\n    fn a() {}\n}", & ["Other",
            "impl Foo"],),
        ],
        &[("impl Foo::a", "impl Foo")],
    )
}
fn trait_impl() -> Project {
    project(
        vec![
            object("Foo", ObjectKind::Struct, "struct Foo;", & []),
            object("impl Tr for Foo", ObjectKind::Impl, "impl Tr for Foo {}", & ["Foo",
            "Tr"]), object("impl Tr for Foo::a", ObjectKind::Function,
            "impl Tr for Foo {\n    fn a(&self) {}\n}", & ["X", "impl Tr for Foo"],),
            object("impl Tr for Foo::b", ObjectKind::Function,
            "impl Tr for Foo {\n    fn b(&self) {}\n}", & ["impl Tr for Foo"],),
            object("X", ObjectKind::Struct, "struct X;", & []),
        ],
        &[
            ("impl Tr for Foo::a", "impl Tr for Foo"),
            ("impl Tr for Foo::b", "impl Tr for Foo"),
        ],
    )
}
#[test]
fn inherent_impl_nodes_disappear_and_pass_their_dependencies_to_the_members() {
    let (assembled, _) = assemble(&inherent());
    assert!(! assembled.objects.contains("impl Foo"));
    let member = assembled.objects.get("impl Foo::a").unwrap();
    assert_eq!(member.dependencies, strings(& ["Foo", "Other"]));
    assert_eq!(member.body, "impl Foo {\n    fn a() {}\n}");
}
#[test]
fn inherent_members_stay_registered_as_members() {
    let (assembled, _) = assemble(&inherent());
    assert_eq!(
        assembled.members.get("impl Foo::a").map(String::as_str), Some("impl Foo")
    );
}
#[test]
fn trait_impl_members_merge_into_one_block() {
    let (assembled, absorbed) = assemble(&trait_impl());
    assert_eq!(absorbed["impl Tr for Foo::a"], "impl Tr for Foo");
    assert_eq!(absorbed["impl Tr for Foo::b"], "impl Tr for Foo");
    assert!(! assembled.objects.contains("impl Tr for Foo::a"));
    assert!(! assembled.objects.contains("impl Tr for Foo::b"));
    let block = assembled.objects.get("impl Tr for Foo").unwrap();
    assert_eq!(block.kind, ObjectKind::Impl);
    assert!(block.body.starts_with("impl Tr for Foo {"));
    assert!(block.body.contains("fn a(&self) {}"));
    assert!(block.body.contains("fn b(&self) {}"));
    let file = parse_file(&block.body).unwrap();
    assert_eq!(file.items.len(), 1);
    assert_eq!(block.dependencies, strings(& ["Foo", "Tr", "X"]));
    assert!(assembled.members.is_empty());
}
#[test]
fn trait_impl_member_with_several_items_keeps_all_of_them() {
    let project = project(
        vec![
            object("impl Tr for Foo", ObjectKind::Impl, "impl Tr for Foo {}", & ["Foo",
            "Tr"]), object("impl Tr for Foo::a", ObjectKind::Function,
            "impl Tr for Foo {\n    #[cfg(unix)]\n    fn a(&self) {}\n\n    #[cfg(not(unix))]\n    fn a(&self) { x(); }\n}",
            & ["impl Tr for Foo"],),
        ],
        &[("impl Tr for Foo::a", "impl Tr for Foo")],
    );
    let (assembled, _) = assemble(&project);
    let block = assembled.objects.get("impl Tr for Foo").unwrap();
    assert!(block.body.contains("#[cfg(unix)]"));
    assert!(block.body.contains("#[cfg(not(unix))]"));
    let file = parse_file(&block.body).unwrap();
    assert_eq!(file.items.len(), 1);
}
#[test]
fn trait_impl_without_members_is_kept() {
    let project = project(
        vec![
            object("Foo", ObjectKind::Struct, "struct Foo;", & []),
            object("impl Send for Foo", ObjectKind::Impl, "impl Send for Foo {}", &
            ["Foo"]),
        ],
        &[],
    );
    let (assembled, _) = assemble(&project);
    let block = assembled.objects.get("impl Send for Foo").unwrap();
    assert_eq!(block.body, "impl Send for Foo {}");
    assert_eq!(block.dependencies, strings(& ["Foo"]));
}
#[test]
fn dependencies_on_merged_members_point_to_the_block() {
    let mut project = trait_impl();
    project
        .objects
        .insert(
            object("user", Function, "fn user() {}", &["impl Tr for Foo::a"]),
        );
    let (assembled, _) = assemble(&project);
    let user = assembled.objects.get("user").unwrap();
    assert_eq!(user.dependencies, strings(& ["impl Tr for Foo"]));
}
#[test]
fn gates_of_removed_objects_are_dropped_and_the_block_keeps_its_own() {
    let mut project = trait_impl();
    project.gates.insert("impl Tr for Foo".into(), "unix".into());
    project.gates.insert("impl Tr for Foo::a".into(), "unix".into());
    let (assembled, _) = assemble(&project);
    assert_eq!(assembled.gates.len(), 1);
    assert!(assembled.gates.contains_key("impl Tr for Foo"));
}
#[test]
fn aliases_of_the_node_move_to_inherent_members() {
    let mut project = inherent();
    let mut aliases = BTreeMap::new();
    aliases.insert("Alias".to_string(), "Foo".to_string());
    project.aliases.insert("impl Foo".into(), aliases);
    let (assembled, _) = assemble(&project);
    assert!(! assembled.aliases.contains_key("impl Foo"));
    assert_eq!(
        assembled.aliases["impl Foo::a"].get("Alias").map(String::as_str), Some("Foo")
    );
}
#[test]
fn aliases_of_merged_members_move_to_the_block() {
    let mut project = trait_impl();
    let mut aliases = BTreeMap::new();
    aliases.insert("Alias".to_string(), "X".to_string());
    project.aliases.insert("impl Tr for Foo::a".into(), aliases);
    let (assembled, _) = assemble(&project);
    assert!(! assembled.aliases.contains_key("impl Tr for Foo::a"));
    assert_eq!(
        assembled.aliases["impl Tr for Foo"].get("Alias").map(String::as_str), Some("X")
    );
}
#[test]
fn unparsable_impl_nodes_are_left_alone() {
    let project = project(
        vec![object("impl Broken", ObjectKind::Impl, "impl Broken {", & [])],
        &[],
    );
    let (assembled, _) = assemble(&project);
    assert!(assembled.objects.contains("impl Broken"));
}
