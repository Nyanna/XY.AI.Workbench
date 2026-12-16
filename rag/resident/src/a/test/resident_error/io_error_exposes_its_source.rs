use crate::a::resident_error::ResidentError;
use std::convert::From;
use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::string::ToString;

#[test]
fn io_error_exposes_its_source() {
    let error = ResidentError::Io {
        path: PathBuf::from("a.rs"),
        source: io::Error::new(io::ErrorKind::PermissionDenied, "denied"),
    };
    let source = error.source().expect("io source");
    assert_eq!(source.to_string(), "denied");
}
