use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChecksumMismatch {
    pub(crate) stored: u64,
    pub(crate) computed: u64,
}
