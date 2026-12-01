use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TransferConfig {
    /// Alignment of entry starts; power of two in `1..=256`.
    pub(crate) align: u64,
}
