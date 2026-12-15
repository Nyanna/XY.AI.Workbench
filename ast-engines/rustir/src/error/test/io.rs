use super::*;
use std::io::ErrorKind::Other;
#[test]
fn io_error_converts() {
    let source = Error::new(Other, "boom");
    assert_eq!(RustirError::from(source), RustirError::Io("boom".into()));
}
