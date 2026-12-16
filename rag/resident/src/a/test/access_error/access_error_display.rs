use crate::a::access_error::AccessError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn access_error_display() {
    let e = AccessError::OutOfBounds {
        offset: 1,
        len: 2,
        region_len: 3,
    };
    assert_eq!(
        e.to_string(), "Zugriff außerhalb der Region: offset=1 len=2 region_len=3"
    );
    assert_eq!(
        AccessError::Backend("x".into()).to_string(), "Speicherzugriff fehlgeschlagen: x"
    );
    let _: &dyn std::error::Error = &e;
}
