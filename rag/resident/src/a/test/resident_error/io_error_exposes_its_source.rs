use crate::a::resident_error::ResidentError;
use std::convert::From;
use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::string::ToString;
use crate::a::resident_error::ResidentError::Io;
use std::io::ErrorKind::PermissionDenied;

#[test]
fn io_error_exposes_its_source() {
    let error = Io {
        path: PathBuf::from("a.rs"),
        source: io::Error::new(PermissionDenied, "denied"),
    };
    let source = error.source().expect("io source");
    assert_eq!(source.to_string(), "denied");
}
