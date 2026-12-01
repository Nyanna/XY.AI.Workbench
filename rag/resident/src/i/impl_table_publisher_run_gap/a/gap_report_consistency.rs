use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GapReportConsistency {
    pub(crate) mappings_applied: usize,
    pub(crate) reclaimed: usize,
}
