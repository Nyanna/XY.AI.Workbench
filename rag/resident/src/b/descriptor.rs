use crate::a::addr::Addr;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Kernel descriptor: start address, slot count and stride in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Descriptor {
    pub(crate) start: Addr,
    pub(crate) slot_count: u32,
    pub(crate) stride: u32,
}
