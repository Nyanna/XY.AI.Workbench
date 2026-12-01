use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResidencyErrorIndex {
    NotAttached,
    TaskAborted,
}

#[cfg(test)]
#[path = "test/residency_error_index.rs"]
mod tests;
