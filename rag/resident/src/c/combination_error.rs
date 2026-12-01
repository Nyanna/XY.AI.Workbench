use crate::b::axis_capability::AxisCapability;
use crate::a::name::Name;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CombinationError {
    /// Empty, containing ',' or '=', or with leading/trailing whitespace.
    InvalidName(String),
    DuplicateAxis(AxisCapability),
    NotSingleValued { axis: AxisCapability, count: usize },
    Parse(String),
}

#[cfg(test)]
#[path = "test/combination_error.rs"]
mod tests;
