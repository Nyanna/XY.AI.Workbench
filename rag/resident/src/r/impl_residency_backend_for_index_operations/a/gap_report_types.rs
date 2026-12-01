use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GapReportTypes {
    pub(crate) slots_hidden: usize,
    pub(crate) reclaimed: usize,
}
