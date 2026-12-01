use crate::a::report_error::ReportError;
use std::string::ToString;

#[test]
fn error_display_is_nonemptySimilarity() {
    assert!(! ReportError::MissingSearchParams.to_string().is_empty());
}
