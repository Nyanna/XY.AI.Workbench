use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Row range of one task in the concatenated sequence list of the batch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RowSpan {
    pub(crate) first_row: usize,
    pub(crate) rows: usize,
}
