use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SelectionError {
    /// No active profile (first failing task) or latch already set.
    NoActiveProfile,
}
