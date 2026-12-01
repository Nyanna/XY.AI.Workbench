use crate::b::byte_range::ByteRange as IndexByteRange;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DirectPlan {
    pub(crate) range: IndexByteRange,
    pub(crate) stride: u64,
}
