use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EnsureSummary {
    pub(crate) loaded: u64,
    pub(crate) already_resident: u64,
    pub(crate) missing: u64,
    pub(crate) failed: u64,
}
