use crate::a::resident_error::ResidentError;
use std::convert::From;
use std::io;
use std::path::PathBuf;
use std::string::ToString;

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
