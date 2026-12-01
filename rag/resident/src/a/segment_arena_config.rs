use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SegmentArenaConfig {
    /// Power of two, at least `MIN_ALIGNMENT`.
    pub(crate) alignment: u64,
    /// Reserve in basis points of the capacity (0..=10_000).
    pub(crate) reserve_bp: u32,
    /// Number of concurrent replacements assumed by the headroom calculation.
    pub(crate) concurrent_replacements: u32,
}
