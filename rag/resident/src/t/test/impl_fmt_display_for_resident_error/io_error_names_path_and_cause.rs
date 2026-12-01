use crate::t::resident_error::ResidentError;
use std::io;
use std::path::PathBuf;

#[test]
fn io_error_names_path_and_cause() {
    let error = ResidentError::Io {
        path: PathBuf::from("/tmp/missing.rs"),
        source: io::Error::new(io::ErrorKind::NotFound, "gone"),
    };
    let text = error.to_string();
    assert!(text.contains("/tmp/missing.rs"), "{text}");
    assert!(text.contains("gone"), "{text}");
}
