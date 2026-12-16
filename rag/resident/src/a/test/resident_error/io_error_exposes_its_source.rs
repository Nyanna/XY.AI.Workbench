use crate::a::resident_error::ResidentError::Io;
use std::convert::From;
use std::error::Error;
use std::io::Error as IoError;
use std::io::ErrorKind::PermissionDenied;
use std::path::PathBuf;
use std::string::ToString;

#[test]
fn io_error_exposes_its_source() {
    let error = Io {
        path: PathBuf::from("a.rs"),
        source: IoError::new(PermissionDenied, "denied"),
    };
    let source = error.source().expect("io source");
    assert_eq!(source.to_string(), "denied");
}
