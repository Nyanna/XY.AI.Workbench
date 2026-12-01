use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum StampError {
    /// The counter has already issued `u64::MAX`.
    Exhausted,
}
