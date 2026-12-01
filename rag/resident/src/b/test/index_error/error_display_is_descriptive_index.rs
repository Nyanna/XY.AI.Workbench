use crate::b::index_error::IndexError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_display_is_descriptiveIndex() {
    assert!(IndexError::NotFound.to_string().contains("unknown"));
    assert!(IndexError::Backend("x".into()).to_string().contains('x'));
}
