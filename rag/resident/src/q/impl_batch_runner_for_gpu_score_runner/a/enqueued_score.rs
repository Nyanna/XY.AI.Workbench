use crate::d::event::Event;
use crate::b::region_handle::RegionHandle;

/// A scoring launch that was put on the lane.
pub(crate) struct EnqueuedScore {
    pub(crate) region: RegionHandle,
    pub(crate) scores_at: usize,
    pub(crate) event: Event,
}
