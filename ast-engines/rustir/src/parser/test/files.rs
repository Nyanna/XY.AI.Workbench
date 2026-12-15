use super::*;
use std::env::temp_dir;
use std::fs::{create_dir_all, remove_dir_all, write};
fn scratch(name: &str) -> PathBuf {
    let dir = temp_dir()
        .join(format!("rustir-files-{name}-{}", std::process::id()));
    let _ = remove_dir_all(&dir);
    create_dir_all(&dir).unwrap();
    dir
}
fn touch(path: &Path) {
    create_dir_all(path.parent().unwrap()).unwrap();
    write(path, "").unwrap();
}
#[test]
fn finds_rust_files_recursively_in_sorted_order() {
    let dir = scratch("sorted");
    touch(&dir.join("b.rs"));
    touch(&dir.join("a/mod.rs"));
    touch(&dir.join("notes.txt"));
    let files = source_files(&dir).unwrap();
    assert_eq!(files, vec![dir.join("a/mod.rs"), dir.join("b.rs")]);
}
#[test]
fn skips_target_and_hidden_directories_but_keeps_test_directories() {
    let dir = scratch("skipped");
    touch(&dir.join("keep.rs"));
    touch(&dir.join("test/x.rs"));
    touch(&dir.join("tests/x.rs"));
    touch(&dir.join("examples/demo.rs"));
    touch(&dir.join("src/tests/x.rs"));
    touch(&dir.join("target/x.rs"));
    touch(&dir.join(".git/x.rs"));
    let mut files = source_files(&dir).unwrap();
    files.sort();
    assert_eq!(
        files, vec![dir.join("keep.rs"), dir.join("src/tests/x.rs"), dir
        .join("test/x.rs")]
    );
}
#[test]
fn skips_nested_packages() {
    let dir = scratch("nested");
    touch(&dir.join("keep.rs"));
    touch(&dir.join("inner/Cargo.toml"));
    touch(&dir.join("inner/src/lib.rs"));
    touch(&dir.join("plain/x.rs"));
    assert_eq!(
        source_files(& dir).unwrap(), vec![dir.join("keep.rs"), dir.join("plain/x.rs")]
    );
}
#[test]
fn the_root_package_itself_is_not_skipped() {
    let dir = scratch("root-manifest");
    touch(&dir.join("Cargo.toml"));
    touch(&dir.join("keep.rs"));
    assert_eq!(source_files(& dir).unwrap(), vec![dir.join("keep.rs")]);
}
#[test]
fn missing_directory_is_an_io_error() {
    let dir = scratch("missing").join("absent");
    assert!(matches!(source_files(& dir), Err(crate ::error::RustirError::Io(_))));
}
