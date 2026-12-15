use super::*;
use std::collections::BTreeMap;
use crate::emit::edits::apply_edits;
use crate::ir::{Object, ObjectTable};
use crate::ir::ObjectKind::{Function, Macro, Struct, TypeAlias};
use syn::parse_file;
fn rewrite(source: &str) -> String {
    rewrite_with(source, &[])
}
fn rewrite_with(source: &str, aliases: &[&str]) -> String {
    let mut table = ObjectTable::new();
    for (name, kind) in [
        ("Object", Struct),
        ("run", Function),
        ("report", Function),
        ("Result", TypeAlias),
        ("shout", Macro),
    ] {
        table
            .insert(Object {
                name: name.into(),
                kind,
                body: String::new(),
                dependencies: Vec::new(),
            });
    }
    let qualifiers: BTreeSet<String> = ["ir", "cli", "report", "demo"]
        .iter()
        .map(|q| q.to_string())
        .collect();
    let aliases: BTreeSet<String> = aliases.iter().map(|a| a.to_string()).collect();
    let file = parse_file(source).unwrap();
    let edits = path_edits(
        &file,
        &Source::new(source),
        &Layout::new(&table, &BTreeMap::new()),
        &qualifiers,
        &aliases,
        &BTreeSet::new(),
    );
    apply_edits(source, edits)
}
#[test]
fn crate_paths_point_at_the_layered_module() {
    assert_eq!(
        rewrite("fn f() -> crate::ir::Object { todo!() }"),
        "fn f() -> crate::a::object::Object { todo!() }"
    );
}
#[test]
fn trailing_segments_are_kept() {
    assert_eq!(
        rewrite("fn f() { crate::ir::Object::new(); }"),
        "fn f() { crate::a::object::Object::new(); }"
    );
}
#[test]
fn module_qualifiers_and_the_crate_name_are_rewritten() {
    assert_eq!(
        rewrite("fn f() { cli::run(); demo::run(); }"),
        "fn f() { crate::a::run::run(); crate::a::run::run(); }"
    );
}
#[test]
fn the_deepest_object_wins_when_module_and_object_share_a_name() {
    assert_eq!(
        rewrite("fn f() { crate::report::report(); }"),
        "fn f() { crate::a::report::report(); }"
    );
    assert_eq!(
        rewrite("fn f() { cli::report::report(1); }"),
        "fn f() { crate::a::report::report(1); }"
    );
}
#[test]
fn foreign_paths_are_left_alone() {
    let source = "fn f() -> std::fmt::Result { fmt::Result::Ok(()) }";
    assert_eq!(rewrite(source), source);
}
#[test]
fn paths_without_a_known_object_are_left_alone() {
    let source = "fn f() { crate::ir::unknown(); }";
    assert_eq!(rewrite(source), source);
}
#[test]
fn macro_paths_are_left_alone() {
    let source = "fn f() { crate::shout!(); }";
    assert_eq!(rewrite(source), source);
}
#[test]
fn nested_generic_arguments_are_rewritten_too() {
    assert_eq!(
        rewrite("fn f() -> Vec<crate::ir::Object> { todo!() }"),
        "fn f() -> Vec<crate::a::object::Object> { todo!() }"
    );
}
#[test]
fn paths_inside_macro_arguments_are_rewritten() {
    assert_eq!(
        rewrite("fn f() { println!(\"{}\", cli::run(crate::ir::Object::new())); }"),
        "fn f() { println!(\"{}\", crate::a::run::run(crate::a::object::Object::new())); }"
    );
}
#[test]
fn macro_tokens_without_known_objects_are_left_alone() {
    let source = "fn f() { println!(\"{}\", std::fmt::Result::Ok(())); }";
    assert_eq!(rewrite(source), source);
}
#[test]
fn local_uses_of_internal_modules_are_removed() {
    assert_eq!(
        rewrite("fn f() { use cli::*; use crate::ir::{a, b}; use std::fmt; run(); }"),
        "fn f() {   use std::fmt; run(); }"
    );
}
#[test]
fn renamed_and_foreign_local_uses_are_kept() {
    let source = "fn f() { use cli::run as go; use Object::*; go(); }";
    assert_eq!(rewrite(source), source);
}
#[test]
fn renamed_modules_are_dropped_and_their_paths_rewritten() {
    assert_eq!(
        rewrite_with("fn f() { use demo::cli as c; c::run(); }", & ["c"]),
        "fn f() {  crate::a::run::run(); }"
    );
}
#[test]
fn uses_through_a_module_alias_are_dropped() {
    assert_eq!(
        rewrite_with("fn f() { use demo::cli as c; use c::run; run(); }", & ["c"]),
        "fn f() {   run(); }"
    );
}
#[test]
fn aliases_known_for_the_object_resolve_without_a_local_use() {
    assert_eq!(
        rewrite_with("fn f() { use base::run; base::run(); }", & ["base"]),
        "fn f() {  crate::a::run::run(); }"
    );
}
#[test]
fn unknown_aliases_are_left_alone() {
    let source = "fn f() { use base::run; base::run(); }";
    assert_eq!(rewrite(source), source);
}
