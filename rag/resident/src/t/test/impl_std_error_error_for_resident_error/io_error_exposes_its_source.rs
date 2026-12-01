use crate::t::resident_error::ResidentError;
use std::error::Error;
use std::io;
use std::path::PathBuf;

#[test]
fn io_error_exposes_its_source() {
    let error = ResidentError::Io {
        path: PathBuf::from("a.rs"),
        source: io::Error::new(io::ErrorKind::PermissionDenied, "denied"),
    };
    let source = error.source().expect("io source");
    assert_eq!(source.to_string(), "denied");
}
