use std::fs::{create_dir_all, write};
use std::path::Path;
use tempfile::tempdir;
use crate::check_project;
fn write_fixture(root: &Path, path: &str, source: &str) {
    let path = root.join(path);
    create_dir_all(path.parent().unwrap()).unwrap();
    write(path, source).unwrap();
}
#[test]
fn rejects_direct_test_attributes_in_production_only() {
    let project = tempdir().unwrap();
    let root = project.path();
    write_fixture(
        root,
        "rust-check.toml",
        "source_roots = ['src', 'tests']\ntest_directories = ['tests', 'checks']\n",
    );
    write_fixture(
        root,
        "src/lib.rs",
        r##"// #[test]
const EXAMPLE: &str = "#[test]";
macro_rules! example { () => { #[test] fn generated() {} }; }
#[tokio::test]
async fn async_test() {}
mod nested {
    #[ /* comment */ test]
    fn misplaced() {}
}
"##,
    );
    for path in ["src/test/helper.rs", "src/checks/helper.rs", "tests/example.rs"] {
        write_fixture(root, path, "#[test]\nfn accepted() {}\n");
    }
    let findings = check_project(root).unwrap();
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0].rule, "production-test-attribute");
    assert_eq!(findings[0].file, root.join("src/lib.rs"));
    assert_eq!(findings[0].line, 7);
}
