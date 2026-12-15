use super::*;
use syn::parse_file;
fn declared(file: &str, source: &str) -> Vec<Declaration> {
    let ast = parse_file(source).unwrap();
    let mut out = Vec::new();
    declarations(Path::new(file), &ast.items, &mut out, false);
    out
}
#[test]
fn path_attribute_is_resolved_next_to_the_declaring_file() {
    let found = declared(
        "r/a/doorbell.rs",
        "#[cfg(test)]\n#[path = \"test/doorbell.rs\"]\nmod tests;",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].targets, vec![PathBuf::from("r/a/test/doorbell.rs")]);
    assert_eq!(found[0].gates, vec!["test".to_string()]);
}
#[test]
fn plain_declarations_use_the_module_directory() {
    let from_root = declared("r/lib.rs", "mod a;");
    assert_eq!(
        from_root[0].targets, vec![PathBuf::from("r/a.rs"), PathBuf::from("r/a/mod.rs")]
    );
    let from_leaf = declared("r/b.rs", "mod c;");
    assert_eq!(
        from_leaf[0].targets, vec![PathBuf::from("r/b/c.rs"),
        PathBuf::from("r/b/c/mod.rs")]
    );
}
#[test]
fn inline_modules_extend_the_gates_and_the_directory() {
    let found = declared(
        "r/lib.rs",
        "#[cfg(unix)] mod outer { #[cfg(test)] mod inner; }",
    );
    assert_eq!(found[0].gates, vec!["unix".to_string(), "test".to_string()]);
    assert_eq!(found[0].targets[0], PathBuf::from("r/outer/inner.rs"));
}
#[test]
fn gates_flow_through_nested_declarations() {
    let mut all = declared("r/lib.rs", "#[cfg(test)] mod a;");
    all.extend(declared("r/a.rs", "mod b;"));
    let gates = file_gates(&all);
    assert_eq!(gates[Path::new("r/a.rs")], vec!["test".to_string()]);
    assert_eq!(gates[Path::new("r/a/b.rs")], vec!["test".to_string()]);
}
#[test]
fn ungated_declarations_leave_files_ungated() {
    let gates = file_gates(&declared("r/lib.rs", "mod a;"));
    assert!(gates.is_empty());
}
