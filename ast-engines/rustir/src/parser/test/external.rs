use super::*;
fn paths(source: &str, names: &[&str]) -> BTreeSet<(String, String)> {
    let file = syn::parse_file(source).unwrap();
    colliding_types(&file, &["dep".to_string()].into(), &names.iter().copied().collect())
}
#[test]
fn types_and_associated_items_record_a_single_path_per_type() {
    let actual = paths(
        "fn f(value: dep::nested::Kind) { let _ = dep::nested::Kind::First;
          match value { dep::nested::Kind::Second => (), _ => () }; }
         fn g() { let _ = dep::Advice::WillNeed; }",
        &["Kind", "Advice", "WillNeed"],
    );
    assert_eq!(
        actual, [("Advice".into(), "dep::Advice".into()), ("Kind".into(),
        "dep::nested::Kind".into()),].into()
    );
}
#[test]
fn only_external_roots_are_used() {
    let actual = paths(
        "mod dep {}
         fn f(_: dep::Kind, _: crate::dep::Kind, _: unknown::Kind) {}
         fn g() { use crate::{other as std}; let _: std::Kind; }
         mod separate { fn f(_: dep::Advice) {} }
         fn absolute(_: ::dep::Absolute) {}",
        &["Kind", "Advice", "Absolute"],
    );
    assert_eq!(
        actual, [("Absolute".into(), "dep::Absolute".into()), ("Advice".into(),
        "dep::Advice".into()),].into()
    );
}
#[test]
fn extern_crate_aliases_report_the_original_path() {
    let actual = paths(
        "extern crate actual as renamed; fn f(_: renamed::Kind) {}",
        &["Kind"],
    );
    assert_eq!(actual, [("Kind".into(), "actual::Kind".into())].into());
}
#[test]
fn unrelated_paths_and_opaque_tokens_do_not_record_conflicts() {
    let actual = paths(
        r#"fn f() { dep::Kind(); dep::utils::Kind(); opaque!(dep::Kind); let _ = "dep::Kind"; }"#,
        &["Kind"],
    );
    assert!(actual.is_empty());
}
