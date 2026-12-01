use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Repetition plan of one combination.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Plan {
    pub(crate) reps: u32,
    pub(crate) slots_per_launch: u32,
    pub(crate) group_reps: u32,
}
