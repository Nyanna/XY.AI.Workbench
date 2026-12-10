use crate::d::event::Event;
use crate::b::region_handle::RegionHandle;
use crate::b::ring_entry::RingEntry;
use crate::a::scoring::Scoring;
use std::vec::Vec;

/// A scoring launch in flight: the ring it scores, the workspace region holding its buffers and
/// what the host needs to turn the dot products into scores.
pub(crate) struct PendingScore {
    pub(crate) ring: Vec<RingEntry>,
    /// Squared document norms in ring order; empty for dot products.
    pub(crate) document_norms: Vec<f32>,
    pub(crate) query: Vec<f32>,
    pub(crate) scoring: Scoring,
    /// Entries of the index the mirror does not hold.
    pub(crate) dropped: usize,
    pub(crate) region: RegionHandle,
    /// Byte offset of the scores in the workspace arena.
    pub(crate) scores_at: usize,
    /// Marks the end of the launch on the lane.
    pub(crate) _event: Event,
}
