use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;

pub(crate) struct DeferredSegment {
    pub(crate) region: RegionHandle,
    pub(crate) epoch: Epoch,
}
