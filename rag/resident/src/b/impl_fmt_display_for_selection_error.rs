use crate::a::selection_error::SelectionError;
use std::fmt;

impl fmt::Display for SelectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SelectionError::NoActiveProfile => f.write_str("no active profile"),
        }
    }
}
