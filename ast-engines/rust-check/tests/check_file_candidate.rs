use std::fs::{create_dir, create_dir_all, remove_file, write};
use tempfile::tempdir;
use rust_check::check_file_candidate;
#[test]
fn checks_virtual_entry_without_reading_other_sources_or_roots() {
    let project = tempdir().unwrap();
    let root = project.path();
    write(root.join("rust-check.toml"), "source_roots = ['not-present', 'src']\n")
        .unwrap();
    create_dir_all(root.join("src/a")).unwrap();
    write(root.join("src/a/unread.rs"), [0xff]).unwrap();
    write(root.join("src/main.rs"), [0xff]).unwrap();
    let candidate = root.join("src/lib.rs");
    let findings = check_file_candidate(&candidate, "fn candidate() {}\n").unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "layer-declarations");
    assert!(check_file_candidate(& candidate, "mod a;\n").unwrap().is_empty());
    assert!(! candidate.exists());
}
#[test]
fn uses_nearest_config_and_project_relative_scope() {
    let project = tempdir().unwrap();
    let root = project.path();
    let nested = root.join("nested");
    create_dir_all(nested.join("code/excluded")).unwrap();
    create_dir(nested.join("tests")).unwrap();
    write(root.join("rust-check.toml"), "not valid toml").unwrap();
    let config = nested.join("rust-check.toml");
    write(&config, "source_roots = ['code']\nexcluded_paths = ['code/excluded']\n")
        .unwrap();
    let invalid = "fn candidate() {}\nuse std::path::Path;\n";
    for path in ["code/lib.rs", "tests/example.rs"] {
        let findings = check_file_candidate(&nested.join(path), invalid).unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "import-header");
    }
    for path in ["code/excluded/lib.rs", "outside.rs"] {
        assert!(check_file_candidate(& nested.join(path), invalid).unwrap().is_empty());
    }
    remove_file(config).unwrap();
    assert!(check_file_candidate(& nested.join("code/lib.rs"), invalid).is_err());
}
