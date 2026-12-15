use crate::c::decode_error::DecodeError;
use crate::b::format_error::FormatError;
use std::clone::Clone;
use std::convert::Into;
use std::string::ToString;
use crate::b::format_error::FormatError::ColumnSchemaMismatch;

#[test]
fn format_error_display_is_unchanged() {
    let e = ColumnSchemaMismatch {
        expected: "a".into(),
        found: "b".into(),
    };
    assert_eq!(DecodeError::Format(e.clone()).to_string(), e.to_string());
}
