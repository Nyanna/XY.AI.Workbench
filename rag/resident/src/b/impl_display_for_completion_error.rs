use crate::a::completion_error::CompletionError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for CompletionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NoIndexAttached => f.write_str("no index attached"),
            StaleMapping => f.write_str("stale mapping"),
        }
    }
}
