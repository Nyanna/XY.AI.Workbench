use crate::a::centroid_id::CentroidId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;
use std::option::Option;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SlotInfo {
    pub(crate) valid: bool,
    pub(crate) tokens: u32,
    /// 0 while never committed; otherwise the running write number (>= 1).
    pub(crate) write_no: u64,
    pub(crate) centroid: Option<CentroidId>,
}
