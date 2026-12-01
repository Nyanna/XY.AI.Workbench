use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RangeFull {
    pub(crate) requested: u64,
    pub(crate) remaining: u64,
}
