use super::*;
use syn::parse_file;
fn objects(source: &str) -> BTreeMap<String, ExternalObject> {
    let file = parse_file(source).unwrap();
    let mut objects = BTreeMap::new();
    collect_external_objects(
        &file,
        &BTreeSet::new(),
        &["local".into()].into(),
        None,
        &mut objects,
    );
    objects
}
fn entry(path: &str, is_type: bool) -> ExternalObject {
    ExternalObject {
        path: path.into(),
        is_type,
    }
}
#[test]
fn types_and_associated_items_record_a_single_path_per_type() {
    let actual = objects(
        "fn f(value: dep::nested::Kind) { let _ = dep::nested::Kind::First;
          match value { dep::nested::Kind::Second => (), _ => () }; }
         fn g() { let _ = dep::Advice::WillNeed; }",
    );
    assert_eq!(
        actual, [("Advice".into(), entry("dep::Advice", true)), ("Kind".into(),
        entry("dep::nested::Kind", true)),].into()
    );
}
#[test]
fn only_external_roots_are_used() {
    let actual = objects(
        "mod dep {}
         fn f(_: dep::Kind, _: crate::dep::Kind, _: local::Kind) {}
         fn g() { use crate::{other as std}; let _: std::Kind; }
         mod separate { fn f(_: dep::Advice) {} }
         fn absolute(_: ::dep::Absolute) {}",
    );
    assert_eq!(
        actual, [("Absolute".into(), entry("dep::Absolute", true)), ("Advice".into(),
        entry("dep::Advice", true)),].into()
    );
}
#[test]
fn extern_crate_aliases_report_the_original_path() {
    let actual = objects("extern crate actual as renamed; fn f(_: renamed::Kind) {}");
    assert_eq!(actual, [("Kind".into(), entry("actual::Kind", true))].into());
}
#[test]
fn unrelated_paths_and_opaque_tokens_do_not_record_objects() {
    let actual = objects(
        r#"fn f() { dep::Kind(); dep::utils::Kind(); opaque!(dep::Kind); let _ = "dep::Kind"; }"#,
    );
    assert!(actual.is_empty());
}
#[test]
fn grouped_imports_keep_their_paths_and_type_evidence() {
    let actual = objects(
        "use dep::{self as lib, Kind as Alias, make, LIMIT};
         fn f(_: Alias) { make(); let _ = LIMIT; let _: lib::Advice; }",
    );
    assert_eq!(
        actual, [("Advice".into(), entry("dep::Advice", true)), ("Kind".into(),
        entry("dep::Kind", true)), ("LIMIT".into(), entry("dep::LIMIT", false)), ("make"
        .into(), entry("dep::make", false)),].into()
    );
}
#[test]
fn generic_and_local_bindings_do_not_confirm_an_external_type() {
    let actual = objects(
        "use dep::Kind;
         fn f<Kind>(_: Kind) {}
         fn g() { struct Kind; let _: Kind; }",
    );
    assert_eq!(actual, [("Kind".into(), entry("dep::Kind", false))].into());
}
#[test]
fn equal_names_keep_one_path_and_prefer_confirmed_types() {
    let actual = objects(
        "use dep::Kind; fn f(_: other::Kind, _: other::Advice, _: dep::Advice) {}",
    );
    assert_eq!(
        actual, [("Advice".into(), entry("dep::Advice", true)), ("Kind".into(),
        entry("other::Kind", true)),].into()
    );
}
