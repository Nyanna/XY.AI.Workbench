use crate::a::completion_error::CompletionError;
use std::string::ToString;

#[test]
fn error_displayCommunication() {
    assert_eq!(CompletionError::NoIndexAttached.to_string(), "no index attached");
    assert_eq!(CompletionError::StaleMapping.to_string(), "stale mapping");
}
