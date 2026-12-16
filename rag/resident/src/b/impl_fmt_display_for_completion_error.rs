use crate::a::completion_error::CompletionError;
use std::fmt;

impl fmt::Display for CompletionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompletionError::NoIndexAttached => f.write_str("no index attached"),
            CompletionError::StaleMapping => f.write_str("stale mapping"),
        }
    }
}
