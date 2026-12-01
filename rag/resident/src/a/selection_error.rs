use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum SelectionError {
    /// Wish is NaN, or a profile position is NaN or outside [0,1].
    InvalidPrecision,
    /// No active profile (first failing task) or latch already set.
    NoActiveProfile,
}
