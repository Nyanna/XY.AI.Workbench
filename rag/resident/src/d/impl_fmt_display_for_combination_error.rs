use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use std::fmt;

impl fmt::Display for CombinationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CombinationError::InvalidName(name) => write!(f, "invalid name {name:?}"),
            CombinationError::DuplicateAxis(axis) => write!(f, "duplicate axis {axis}"),
            CombinationError::NotSingleValued { axis, count } => {
                write!(f, "axis {axis} carries {count} values, expected one")
            }
            CombinationError::Parse(text) => write!(f, "cannot parse combination: {text}"),
        }
    }
}
