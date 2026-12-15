use super::{conjoin, without_test};
#[test]
fn flattens_nested_conjunctions_and_keeps_each_term_once() {
    assert_eq!(
        conjoin(["all(all(unix,), feature = \"a,b\")", "unix", "feature=\"a,b\""])
        .as_deref(), Some("all(unix, feature = \"a,b\")"),
    );
}
#[test]
fn preserves_terms_under_other_operators() {
    assert_eq!(
        conjoin(["any(unix, windows)", "not(all(test, unix))", "unix"]).as_deref(),
        Some("all(any (unix , windows), not (all (test , unix)), unix)"),
    );
}
#[test]
fn handles_empty_and_single_conjunctions() {
    assert_eq!(conjoin([]), None);
    assert_eq!(conjoin(["all(all())"]).as_deref(), Some("all()"));
    assert_eq!(conjoin(["all()", "unix"]).as_deref(), Some("unix"));
}
#[test]
fn removes_test_only_from_conjunctions() {
    assert_eq!(without_test("test"), None);
    assert_eq!(without_test("all(test, all(test))"), None);
    assert_eq!(
        without_test("all(unix, all(test, target_pointer_width = \"64\"))").as_deref(),
        Some("all(unix, target_pointer_width = \"64\")")
    );
    for gate in ["any(test, unix)", "not(test)", "feature = \"test\""] {
        assert_eq!(without_test(gate).as_deref(), Some(gate));
    }
}
