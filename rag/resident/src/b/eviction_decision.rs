use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::a::index_id::IndexId;
use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EvictionDecision {
    pub(crate) index: IndexId,
    pub(crate) victim: EvictKey,
    pub(crate) segment: SegmentId,
    /// Size as used in the priority: `max(size, 1)`.
    pub(crate) size: u64,
    /// Tracked bytes the entry occupied.
    pub(crate) bytes: u64,
    pub(crate) hits: u64,
    pub(crate) reason: EvictReason,
}
