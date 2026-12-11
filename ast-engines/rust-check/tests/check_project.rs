use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::tempdir;

fn write(root: &Path, file: &str, source: &str) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, source).unwrap();
}

fn run(root: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rust-check"))
        .arg(root)
        .output()
        .unwrap()
}

fn violations(root: &Path) -> String {
    let output = run(root);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(!stderr.contains("rust-syntax"), "{stderr}");
    stderr
}

#[test]
fn checks_matching_test_footers_and_ignores_comments_strings_and_macro_templates() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(
        root,
        "rust-check.toml",
        "cfg_test_directory = 'checks'\nsource_roots = ['code']\n",
    );
    write(
        root,
        "code/feature.rs",
        r##"
// #[cfg(test)]
const EXAMPLE: &str = r#"#[cfg(test)]"#;
macro_rules! example { () => { #[cfg(test)] fn example() {} }; }
#[cfg(test)]
#[path = "checks/feature.rs"]
mod tests;
"##,
    );
    write(root, "code/checks/feature.rs", "#[test]\nfn example() {}\n");
    let output = run(root);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    write(
        root,
        "code/checks/helpers/nested.rs",
        "#![cfg(test)]\nmod child { #[cfg ( /* comment */ test, )] fn helper() {} }\n",
    );
    write(
        root,
        "code/absent.rs",
        "#[cfg(test)]\n#[path = \"checks/absent.rs\"]\nmod tests;\n",
    );
    write(root, "code/unwired.rs", "fn no_footer() {}\n");
    write(root, "code/checks/unwired.rs", "#[test]\nfn example() {}\n");
    write(
        root,
        "code/misplaced.rs",
        "#[cfg(test)]\n#[path = \"checks/misplaced.rs\"]\nmod tests;\nfn after_footer() {}\n",
    );
    write(
        root,
        "code/checks/misplaced.rs",
        "#[test]\nfn example() {}\n",
    );
    let findings = violations(root);
    assert_eq!(findings.matches("nested-test-cfg").count(), 2, "{findings}");
    assert_eq!(
        findings.matches("test-module-footer").count(),
        3,
        "{findings}"
    );
}

#[test]
fn checks_configured_layer_order_grouped_reexports_and_relative_paths() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(root, "rust-check.toml", "[layers]\nordered = ['low', 'middle', 'high']\ncontiguous_directories = true\nentry_file = 'lib.rs'\n");
    write(root, "src/lib.rs", "mod low;\n");
    write(root, "src/low/api.rs", "pub use crate::{low::X, high::Y};\nfn f() { super::super::high::go(); }\n#[cfg(test)] fn ignored() { crate::high::go(); }\n");
    write(root, "src/high/api.rs", "use crate::low::X;\n");
    let findings = violations(root);
    assert_eq!(findings.matches("layer-direction").count(), 2, "{findings}");
    assert!(findings.contains("layer-directories"), "{findings}");
    assert!(findings.contains("layer-declarations"), "{findings}");
}

#[test]
fn checks_aliases_public_signatures_and_non_leaf_items() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(
        root,
        "rust-check.toml",
        r#"
no_alias_chains = true
forbidden_import_root = '^_legacy$'
forbidden_import_segment = '^l[0-9]{3}$'
forbidden_public_types = ['Internal']
forbid_public_raw_pointers = true
public_api_exceptions = ['interop.rs']
forbidden_file_stems = ['helpers']
declarations_only_in_non_leaf = true
no_compile_time_assertions = true
"#,
    );
    write(
        root,
        "src/branch.rs",
        "mod child;\npub use crate::api::export;\nfn implementation() {}\n",
    );
    write(root, "src/branch/child.rs", "\n");
    write(
        root,
        "src/helpers.rs",
        "const _: () = ();\nconst_assert!(true);\n",
    );
    write(root, "src/interop.rs", "pub fn exempt(_: Internal) {}\n");
    write(
        root,
        "src/api.rs",
        r#"
use crate::detail as alias;
use {alias::Nested as Renamed, _legacy::Thing, crate::l010::Thing2};
pub fn export(_: &Internal) -> *const u8 { std::ptr::null() }
pub(crate) fn private(_: Internal) {}
pub fn body_only() { let _: Option<Internal> = None; }
"#,
    );
    let findings = violations(root);
    assert_eq!(findings.matches("import-alias").count(), 3, "{findings}");
    assert_eq!(findings.matches("public-api").count(), 2, "{findings}");
    assert_eq!(findings.matches("non-leaf").count(), 1, "{findings}");
    assert_eq!(findings.matches("file-name").count(), 1, "{findings}");
    assert_eq!(
        findings.matches("compile-time-assertion").count(),
        2,
        "{findings}"
    );
}
