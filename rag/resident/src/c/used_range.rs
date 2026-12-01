use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UsedRange {
    pub(crate) region: RegionHandle,
    pub(crate) used: u64,
}
