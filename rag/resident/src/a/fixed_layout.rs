use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

/// Fixed layout: slot i occupies `[base + i*stride, base + (i+1)*stride)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FixedLayout {
    pub(crate) base: u64,
    pub(crate) stride: u32,
    pub(crate) count: u32,
}
