use std::fs::{create_dir_all, File};
use std::io::Write;
use std::path::Path;
use rust_check::{check_project, Diagnostic};
use tempfile::tempdir;
use std::process::{Command, Stdio};
fn write(root: &Path, file: &str, source: &str) {
    let path = root.join(file);
    create_dir_all(path.parent().unwrap()).unwrap();
    File::create(path).unwrap().write_all(source.as_bytes()).unwrap();
}
fn assert_rules(findings: &[Diagnostic], expected: &[&str]) {
    let mut actual: Vec<_> = findings.iter().map(|finding| finding.rule).collect();
    actual.sort_unstable();
    let mut expected = expected.to_vec();
    expected.sort_unstable();
    assert_eq!(actual, expected, "{findings:#?}");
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
    assert!(check_project(root).unwrap().is_empty());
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
    write(root, "code/checks/misplaced.rs", "#[test]\nfn example() {}\n");
    assert_rules(
        &check_project(root).unwrap(),
        &["nested-test-cfg", "nested-test-cfg", "test-module-footer"],
    );
}
#[test]
fn checks_configured_layer_order_grouped_reexports_and_relative_paths() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(
        root,
        "rust-check.toml",
        "disabled_rules = ['test-module-footer']\n[layers]\nordered = ['low', 'middle', 'high']\nentry_file = 'lib.rs'\n",
    );
    write(root, "src/lib.rs", "mod low;\n");
    write(
        root,
        "src/low/api.rs",
        "pub use crate::{low::X, high::Y};\nfn f() { super::super::high::go(); }\n#[cfg(test)] fn ignored() { crate::high::go(); }\n",
    );
    write(root, "src/high/api.rs", "use crate::low::X;\n");
    assert_rules(
        &check_project(root).unwrap(),
        &[
            "layer-declarations",
            "layer-directories",
            "layer-direction",
            "layer-direction",
            "qualified-path",
            "qualified-path",
        ],
    );
}
#[test]
fn infers_alphabetic_layers_and_checks_for_gaps() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(root, "src/main.rs", "mod a;\n");
    write(root, "src/a/item.rs", "use crate::c::item;\n");
    write(root, "src/c/item.rs", "fn item() {}\n");
    assert_rules(
        &check_project(root).unwrap(),
        &["layer-declarations", "layer-directories", "layer-direction"],
    );
    write(root, "src/main.rs", "mod a;\nmod b;\nmod c;\n");
    write(root, "src/a/item.rs", "fn item() {}\n");
    write(root, "src/b/item.rs", "use crate::a::item;\n");
    assert!(check_project(root).unwrap().is_empty());
}
#[test]
fn checks_default_test_layout_unless_rules_are_disabled() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(root, "src/helpers.rs", "#[cfg(test)] fn misplaced() {}\n");
    write(root, "src/test/helpers.rs", "#![cfg(test)]\n");
    assert_rules(
        &check_project(root).unwrap(),
        &["file-name", "nested-test-cfg", "test-module-footer"],
    );
    write(
        root,
        "rust-check.toml",
        "disabled_rules = ['file-name', 'nested-test-cfg', 'test-module-footer']\n",
    );
    assert!(check_project(root).unwrap().is_empty());
    write(root, "rust-check.toml", "disabled_rules = ['not-a-rule']\n");
    assert_eq!(
        check_project(root).unwrap_err().to_string(),
        "unknown disabled rule `not-a-rule`"
    );
}
#[test]
fn checks_aliases_public_signatures_and_non_leaf_items() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(
        root,
        "rust-check.toml",
        r#"
forbidden_import_root = '^_legacy$'
forbidden_import_segment = '^l[0-9]{3}$'
forbidden_public_types = ['Internal']
public_api_exceptions = ['interop.rs']
"#,
    );
    write(
        root,
        "src/branch.rs",
        "mod child;\npub use crate::api::export;\nfn implementation() {}\n",
    );
    write(root, "src/branch/child.rs", "\n");
    write(root, "src/helpers.rs", "const _: () = ();\nconst_assert!(true);\n");
    write(root, "src/interop.rs", "pub fn exempt(_: Internal) {}\n");
    write(
        root,
        "src/api.rs",
        r#"
use crate::detail as alias;
use std::ptr::null;
use {alias::Nested as Renamed, _legacy::Thing, crate::l010::Thing2};
pub fn export(_: &Internal) -> *const u8 { null() }
pub(crate) fn private(_: Internal) {}
pub fn body_only() { let _: Option<Internal> = None; }
"#,
    );
    assert_rules(
        &check_project(root).unwrap(),
        &[
            "compile-time-assertion",
            "compile-time-assertion",
            "file-name",
            "import-alias",
            "import-alias",
            "import-alias",
            "non-leaf",
            "public-api",
            "public-api",
        ],
    );
}
#[test]
fn reports_syntax_errors_without_running_file_rules_on_invalid_sources() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(root, "rust-check.toml", "forbidden_file_stems = ['helpers']\n");
    write(root, "src/helpers.rs", "fn broken( \n");
    write(root, "src/nested/helpers.rs", "fn valid() {}\n");
    let findings = check_project(root).unwrap();
    assert_rules(&findings, &["rust-syntax", "file-name"]);
    assert_eq!(findings[0].file, root.join("src/helpers.rs"));
    assert_eq!(findings[0].line, 1);
    assert_eq!(findings[1].file, root.join("src/nested/helpers.rs"));
}
#[test]
fn skips_excluded_paths_without_skipping_similarly_named_paths() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(
        root,
        "rust-check.toml",
        "excluded_paths = ['src/generated', 'tests/generated.rs']\n",
    );
    write(root, "src/generated/nested/mod.rs", "fn broken( \n");
    write(root, "src/generated_manual/helpers.rs", "fn valid() {}\n");
    write(root, "tests/generated.rs", "fn broken( \n");
    write(root, "tests/manual.rs", "fn broken( \n");
    let findings = check_project(root).unwrap();
    assert_rules(&findings, &["file-name", "rust-syntax"]);
    assert_eq!(findings[0].file, root.join("src/generated_manual/helpers.rs"));
    assert_eq!(findings[1].file, root.join("tests/manual.rs"));
}
#[test]
fn checks_for_the_configured_entry_in_each_source_root() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(
        root,
        "rust-check.toml",
        "source_roots = ['first', 'second']\ndisabled_rules = ['layer-directories']\n[layers]\nordered = ['low']\nentry_file = 'lib.rs'\n",
    );
    write(root, "first/lib.rs", "mod low;\n");
    write(root, "first/low/item.rs", "fn item() {}\n");
    write(root, "second/other.rs", "fn other() {}\n");
    let findings = check_project(root).unwrap();
    assert_rules(&findings, &["layer-declarations"]);
    assert_eq!(findings[0].file, root.join("second/lib.rs"));
}
#[test]
fn validates_rule_configuration_before_reading_sources() {
    let project = tempdir().unwrap();
    let root = project.path();
    for (config, expected) in [
        (
            "cfg_test_directory = 'nested/tests'",
            "cfg_test_directory must be a single directory name",
        ),
        (
            "[layers]\nordered = ['low', 'low']",
            "layers.ordered must contain distinct layer names",
        ),
    ] {
        write(root, "rust-check.toml", config);
        assert_eq!(check_project(root).unwrap_err().to_string(), expected);
    }
}
#[test]
fn cli_distinguishes_clean_projects_findings_and_errors() {
    let project = tempdir().unwrap();
    let root = project.path();
    let exit_code = || {
        Command::new(env!("CARGO_BIN_EXE_rust-check"))
            .arg(root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .code()
    };
    write(root, "src/lib.rs", "fn valid() {}\n");
    assert_eq!(exit_code(), Some(0));
    write(root, "src/lib.rs", "fn broken(\n");
    assert_eq!(exit_code(), Some(1));
    write(root, "rust-check.toml", "source_roots = []\n");
    assert_eq!(exit_code(), Some(2));
}
#[test]
fn allows_compile_time_assertions_only_in_function_bodies_under_test_directories() {
    let project = tempdir().unwrap();
    let root = project.path();
    let source = r#"use static_assertions::assert_type_eq_all;
const _: () = { assert!(true); };
const VALUE: usize = { assert!(true); 1 };
static_assertions::assert_cfg!(unix);
const ORDINARY: usize = 1;
fn runtime() { assert_eq!(ORDINARY, 1); }
struct Checks;
impl Checks {
    fn verify() {
        const { assert!(true); }
        assert_type_eq_all!(u8, u8);
    }
}
"#;
    write(root, "src/lib.rs", source);
    write(root, "src/test/unit.rs", source);
    write(root, "tests/nested/integration.rs", source);
    write(root, "src/testing/other.rs", "fn check() { const_assert!(true); }\n");
    let findings = check_project(root).unwrap();
    let expected_rules = [
        ["compile-time-assertion"; 13].as_slice(),
        &["qualified-path"; 3],
    ]
        .concat();
    assert_rules(&findings, &expected_rules);
    for (path, expected) in [
        ("src/lib.rs", &[1, 2, 3, 4, 10, 11][..]),
        ("src/test/unit.rs", &[2, 3, 4]),
        ("tests/nested/integration.rs", &[2, 3, 4]),
        ("src/testing/other.rs", &[1]),
    ] {
        let lines: Vec<_> = findings
            .iter()
            .filter(|finding| {
                finding.rule == "compile-time-assertion" && finding.file.ends_with(path)
            })
            .map(|finding| finding.line)
            .collect();
        assert_eq!(lines, expected, "{path}");
    }
}
#[test]
fn rejects_logging_in_module_and_integration_tests_but_not_production() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(root, "src/lib.rs", "fn run() { log::info!(\"running\"); }\n");
    write(root, "src/test/unit.rs", "fn run() { println!(\"running\"); }\n");
    write(
        root,
        "tests/nested/integration.rs",
        r#"
#[tracing_test::traced_test]
fn run() {
    tracing::info!("running");
    assert!(logs_contain("running"));
}
fn structured() {
    // eprintln!("not code");
    assert_eq!(format!("{}!", "dbg"), "dbg!");
}
"#,
    );
    write(root, "test/standalone.rs", "fn run() { std::dbg!(42); }\n");
    let findings = check_project(root).unwrap();
    let expected_rules = [["test-logging"; 5].as_slice(), &["qualified-path"; 3]]
        .concat();
    assert_rules(&findings, &expected_rules);
    let logging: Vec<_> = findings
        .iter()
        .filter(|finding| finding.rule == "test-logging")
        .collect();
    assert_eq!(
        logging.iter().filter(| finding | finding.file.ends_with("integration.rs"))
        .count(), 3
    );
    assert!(logging.iter().any(| finding | finding.file.ends_with("src/test/unit.rs")));
    assert!(
        logging.iter().any(| finding | finding.file.ends_with("test/standalone.rs"))
    );
}
#[test]
fn checks_architecture_predicates_in_attributes_and_cfg_macros() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(
        root,
        "src/lib.rs",
        r##"
#![cfg(target_arch = "x86_64")]
#[cfg(any(unix, all(target_arch /* comment */ = "aarch64", windows)))]
fn alternative() {}
#[cfg_attr(target_arch = "arm", allow(dead_code))]
fn conditioned() {}
#[cfg_attr(unix, cfg_attr(windows, cfg(not(target_arch = "riscv64"))))]
fn nested_attribute() {}
#[cfg_attr(target_arch = r#"x86_64"#, custom(target_arch = "other"))]
fn allowed() {
    let _ = cfg!(target_arch = "x86");
    let _ = cfg!(all(target_arch = "x86_64", feature = "arm"));
    let _ = "cfg!(target_arch = \"wasm32\")";
}
"##,
    );
    write(
        root,
        "tests/integration.rs",
        "#[cfg(target_arch = \"wasm32\")] fn run() {}\n",
    );
    assert_rules(&check_project(root).unwrap(), &["target-arch"; 5]);
}
#[test]
fn allows_imports_only_in_the_file_header() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(
        root,
        "src/lib.rs",
        r#"
//! Header documentation
extern crate core;
mod child;
#[allow(unused_imports)]
pub use crate::child::Item;
fn run() {
    use std::fs;
    if true { use std::io; }
    let _ = "use std::fmt;";
}
mod inline { use std::str; }
use std::path::Path;
"#,
    );
    write(root, "src/child.rs", "pub struct Item;\n");
    write(root, "tests/integration.rs", "fn run() { extern crate core; }\n");
    assert_rules(&check_project(root).unwrap(), &["import-header"; 5]);
}
#[test]
fn applies_rules_when_tests_are_an_explicit_source_root_and_allows_opt_out() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(root, "rust-check.toml", "source_roots = ['tests']\n");
    write(
        root,
        "tests/integration.rs",
        r#"
#[cfg(target_arch = "arm")]
fn run() { use std::io; log::info!("running"); }
"#,
    );
    assert_rules(
        &check_project(root).unwrap(),
        &["target-arch", "import-header", "test-logging", "qualified-path"],
    );
    write(
        root,
        "rust-check.toml",
        r#"
source_roots = ['tests']
disabled_rules = ['target-arch', 'import-header', 'test-logging', 'qualified-path']
"#,
    );
    assert_rules(&check_project(root).unwrap(), &[]);
}
