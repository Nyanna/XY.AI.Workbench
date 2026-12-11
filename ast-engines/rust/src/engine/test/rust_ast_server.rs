use std::fs;

use super::{Resolved, RustAstServer, rust_ast_engine};

#[test]
fn persist_checks_the_rendered_candidate_before_writing() {
    let project = tempfile::tempdir().unwrap();
    let source_root = project.path().join("src");
    fs::create_dir(&source_root).unwrap();
    let config = project.path().join("rust-check.toml");
    fs::write(&config, "").unwrap();
    let path = source_root.join("lib.rs");
    let original = "fn original() {}\n";
    fs::write(&path, original).unwrap();
    let server = RustAstServer::new();
    assert_eq!(server.cache.get(&path).unwrap().source, original);

    let persist = |source| server.persist(Resolved {
        file: rust_ast_engine::parse_file(source).unwrap(),
        path: Some(path.clone()),
    });
    let error = persist("fn candidate() {} use std::path::Path;").unwrap_err();
    assert!(error.message().contains("[import-header]"));
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    assert_eq!(server.cache.get(&path).unwrap().source, original);

    let written = persist("use std::path::Path; fn candidate() {}").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), written);
    assert_eq!(server.cache.get(&path).unwrap().source, written);

    fs::write(&config, "invalid = [").unwrap();
    let error = persist("fn another() {}").unwrap_err();
    assert!(error.message().contains("architecture check failed"));
    assert_eq!(fs::read_to_string(&path).unwrap(), written);

    fs::remove_file(config).unwrap();
    let unchecked = persist("fn unchecked() {} use std::path::Path;").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), unchecked);
}
