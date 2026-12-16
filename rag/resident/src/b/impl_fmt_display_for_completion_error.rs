use crate::a::completion_error::CompletionError::NoIndexAttached;
use crate::a::completion_error::CompletionError::StaleMapping;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::completion_error::CompletionError;
use std::fmt;

impl Display for CompletionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NoIndexAttached => f.write_str("no index attached"),
            StaleMapping => f.write_str("stale mapping"),
        }
    }
}
