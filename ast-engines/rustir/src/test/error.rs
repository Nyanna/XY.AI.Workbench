use super::*;
use std::io::Error;
use std::io::ErrorKind::Other;
use super::RustirError::{NameConflicts, NotFound, Parse, TargetNotEmpty};
#[test]
fn usage_display() {
    assert_eq!(RustirError::Usage("x".into()).to_string(), "usage error: x");
}
#[test]
fn not_found_display() {
    let error = NotFound(PathBuf::from("/a/b"));
    assert_eq!(error.to_string(), "not found: /a/b");
}
#[test]
fn io_error_converts() {
    let source = Error::new(Other, "boom");
    assert_eq!(RustirError::from(source), RustirError::Io("boom".into()));
}
#[test]
fn parse_display() {
    let error = Parse {
        path: PathBuf::from("/x.rs"),
        message: "bad".into(),
    };
    assert_eq!(error.to_string(), "parse error in /x.rs: bad");
}
#[test]
fn conflicts_display_points_to_the_report() {
    let error = NameConflicts(
        vec![
            NameConflict { name : "A".into(), files : vec![PathBuf::from("/a.rs"),
            PathBuf::from("/b.rs")], external_paths : Vec::new(), }, NameConflict { name
            : "B".into(), files : vec![PathBuf::from("/c.rs")], external_paths :
            vec!["dep::B".into()], },
        ],
    );
    assert_eq!(error.to_string(), "2 name conflict(s), see name-conflicts.yaml");
}
#[test]
fn target_not_empty_display() {
    let error = TargetNotEmpty(PathBuf::from("/out"));
    assert_eq!(error.to_string(), "target directory is not empty: /out");
}
