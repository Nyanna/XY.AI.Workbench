use super::*;
use syn::parse_file;
fn collect(source: &str) -> Collected {
    let file = parse_file(source).unwrap();
    let mut out = Collected::default();
    collect_items(Path::new("x.rs"), source, &file.items, &mut out);
    out
}
fn names(collected: &Collected) -> Vec<&str> {
    collected.objects.iter().map(|l| l.object.name.as_str()).collect()
}
#[test]
fn collects_all_addressable_kinds() {
    let collected = collect(
        "struct S; enum E {} union U { a: u8 } trait T {} type A = u8; fn f() {} \
         const C: u8 = 1; static ST: u8 = 1; macro_rules! m { () => {} }",
    );
    let kinds: Vec<ObjectKind> = collected
        .objects
        .iter()
        .map(|l| l.object.kind)
        .collect();
    assert_eq!(
        kinds, vec![ObjectKind::Struct, ObjectKind::Enum, ObjectKind::Union,
        ObjectKind::Trait, ObjectKind::TypeAlias, ObjectKind::Function,
        ObjectKind::Const, ObjectKind::Static, ObjectKind::Macro,]
    );
}
#[test]
fn body_is_the_original_item_text() {
    let collected = collect("/// doc\npub struct S {\n    a: u8,\n}\n");
    assert_eq!(
        collected.objects[0].object.body, "/// doc\npub struct S {\n    a: u8,\n}"
    );
}
#[test]
fn location_is_recorded_outside_the_object() {
    let collected = collect("struct S;");
    assert_eq!(collected.objects[0].file, PathBuf::from("x.rs"));
}
#[test]
fn test_only_items_are_collected_with_a_test_gate() {
    let collected = collect(
        "fn kept() {} #[cfg(test)] fn hidden() {} #[test] fn case() {} \
         #[cfg(test)] mod tests { pub fn inner() {} }",
    );
    let gated: Vec<(&str, Option<&str>)> = collected
        .objects
        .iter()
        .map(|l| (l.object.name.as_str(), l.gate.as_deref()))
        .collect();
    assert_eq!(
        gated, vec![("kept", None), ("hidden", Some("test")), ("case", None), ("inner",
        Some("test"))]
    );
}
#[test]
fn keeps_items_under_cfg_not_test() {
    let collected = collect("#[cfg(not(test))] fn kept() {}");
    assert_eq!(names(& collected), vec!["kept"]);
}
#[test]
fn descends_into_inline_modules_but_not_function_bodies() {
    let collected = collect("mod m { pub struct Inner; } fn f() { struct Local; }");
    assert_eq!(names(& collected), vec!["Inner", "f"]);
}
#[test]
fn ignores_underscore_constants_and_macro_invocations() {
    let collected = collect("const _: () = (); invoke! { x }");
    assert!(collected.objects.is_empty());
}
#[test]
fn dependencies_exclude_own_name() {
    let collected = collect("struct Node { next: Option<Box<Node>>, data: Data }");
    let deps = &collected.objects[0].object.dependencies;
    assert!(deps.contains(& "Data".to_string()));
    assert!(! deps.contains(& "Node".to_string()));
}
#[test]
fn inherent_impl_becomes_a_node_and_member_objects() {
    let collected = collect("impl Target { fn make() -> Output { todo!() } }");
    assert_eq!(names(& collected), vec!["impl Target", "impl Target::make"]);
    let node = &collected.objects[0].object;
    assert_eq!(node.kind, ObjectKind::Impl);
    assert_eq!(node.body, "impl Target {}");
    let member = &collected.objects[1].object;
    assert_eq!(member.kind, ObjectKind::Function);
    assert!(member.body.starts_with("impl Target {\n    fn make()"));
    assert!(member.dependencies.contains(& "Output".to_string()));
    assert!(member.dependencies.contains(& "impl Target".to_string()));
    let info = &collected.members[0];
    assert_eq!(info.owner, "impl Target");
    assert_eq!(info.ident, "make");
    assert_eq!(info.target.as_deref(), Some("Target"));
    assert!(info.inherent);
}
#[test]
fn blocks_with_the_same_header_share_one_node() {
    let collected = collect("impl Target { fn a() {} } impl Target { fn b() {} }");
    assert_eq!(
        names(& collected), vec!["impl Target", "impl Target::a", "impl Target::b"]
    );
}
#[test]
fn blocks_with_different_generic_arguments_are_distinct_nodes() {
    let collected = collect("impl Wrap<A> { fn new() {} } impl Wrap<B> { fn new() {} }");
    assert_eq!(
        names(& collected), vec!["impl Wrap<A>", "impl Wrap<A>::new", "impl Wrap<B>",
        "impl Wrap<B>::new"]
    );
}
#[test]
fn member_kinds_follow_the_item_kind() {
    let collected = collect(
        "impl Tr for S { type Out = u8; const N: u8 = 1; fn f() {} }",
    );
    let kinds: Vec<ObjectKind> = collected
        .objects
        .iter()
        .map(|l| l.object.kind)
        .collect();
    assert_eq!(
        kinds, vec![ObjectKind::Impl, ObjectKind::TypeAlias, ObjectKind::Const,
        ObjectKind::Function]
    );
}
#[test]
fn member_attributes_contribute_to_the_member_gate_only() {
    let collected = collect("impl S { #[cfg(unix)] fn f() {} }");
    assert_eq!(collected.objects[0].gate, None);
    assert_eq!(collected.objects[1].gate.as_deref(), Some("unix"));
}
#[test]
fn cfg_alternatives_of_one_member_share_one_object() {
    let collected = collect(
        "impl S {\n    #[cfg(unix)]\n    fn f(&self) { a(); }\n    #[cfg(not(unix))]\n    fn f(&self) { b(); }\n}",
    );
    let members: Vec<_> = collected
        .objects
        .iter()
        .filter(|l| l.object.name == "impl S::f")
        .collect();
    assert_eq!(members.len(), 1);
    let member = members[0];
    assert_eq!(member.gate.as_deref(), Some("any(unix, not (unix))"));
    assert!(member.object.body.contains("#[cfg(unix)]"));
    assert!(member.object.body.contains("#[cfg(not(unix))]"));
    assert!(member.object.dependencies.contains(& "a".to_string()));
    assert!(member.object.dependencies.contains(& "b".to_string()));
    assert_eq!(collected.members.len(), 1);
    let file = parse_file(&member.object.body).unwrap();
    assert_eq!(file.items.len(), 1);
}
#[test]
fn an_ungated_alternative_removes_the_member_gate() {
    let collected = collect("impl S { #[cfg(unix)] fn f() {} fn f() {} }");
    let member = collected
        .objects
        .iter()
        .find(|l| l.object.name == "impl S::f")
        .unwrap();
    assert_eq!(member.gate, None);
}
#[test]
fn trait_impl_node_names_trait_and_target_and_depends_on_both() {
    let collected = collect("impl Contract for &Target {}");
    assert_eq!(names(& collected), vec!["impl Contract for &Target"]);
    let dependencies = &collected.objects[0].object.dependencies;
    assert!(dependencies.contains(& "Contract".to_string()));
    assert!(dependencies.contains(& "Target".to_string()));
}
#[test]
fn generic_parameter_is_not_an_impl_target() {
    let collected = collect("impl<T: Loader> Describe for T { fn d(&self) {} }");
    let info = &collected.members[0];
    assert_eq!(info.target, None);
    assert!(! info.inherent);
}
#[test]
fn module_declarations_are_remembered_including_test_modules() {
    let collected = collect("mod a; pub mod b { fn f() {} } #[cfg(test)] mod tests;");
    let modules: Vec<&str> = collected.modules.iter().map(String::as_str).collect();
    assert_eq!(modules, vec!["a", "b", "tests"]);
}
#[test]
fn cfg_of_modules_and_items_accumulates_into_the_gate() {
    let collected = collect(
        "#[cfg(unix)] mod m { #[cfg(target_pointer_width = \"64\")] pub fn a() {} pub fn b() {} } pub fn c() {}",
    );
    let gates: Vec<Option<&str>> = collected
        .objects
        .iter()
        .map(|l| l.gate.as_deref())
        .collect();
    assert_eq!(
        gates, vec![Some("all(unix, target_pointer_width = \"64\")"), Some("unix"), None]
    );
}
#[test]
fn impls_in_gated_modules_carry_the_gate() {
    let collected = collect("#[cfg(unix)] mod m { impl Target { fn f() {} } }");
    assert_eq!(collected.objects[0].gate.as_deref(), Some("unix"));
    assert_eq!(collected.objects[1].gate.as_deref(), Some("unix"));
}
