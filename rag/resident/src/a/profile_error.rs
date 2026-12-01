use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ProfileError {
    InvalidThreshold(f64),
}
