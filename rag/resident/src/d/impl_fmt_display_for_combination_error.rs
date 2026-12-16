use crate::c::combination_error::CombinationError::DuplicateAxis;
use crate::c::combination_error::CombinationError::InvalidName;
use crate::c::combination_error::CombinationError::NotSingleValued;
use crate::c::combination_error::CombinationError::Parse;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use std::fmt;

impl Display for CombinationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidName(name) => write!(f, "invalid name {name:?}"),
            DuplicateAxis(axis) => write!(f, "duplicate axis {axis}"),
            NotSingleValued { axis, count } => {
                write!(f, "axis {axis} carries {count} values, expected one")
            }
            Parse(text) => write!(f, "cannot parse combination: {text}"),
        }
    }
}
