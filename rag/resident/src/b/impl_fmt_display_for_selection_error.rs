use crate::a::selection_error::SelectionError;
use std::fmt;
use crate::a::selection_error::SelectionError::NoActiveProfile;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for SelectionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            NoActiveProfile => f.write_str("no active profile"),
        }
    }
}
