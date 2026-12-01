use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use crate::a::tier_eviction::TierEviction;

pub(crate) struct DeferredEviction {
    pub(crate) region: RegionHandle,
    pub(crate) epoch: Epoch,
    pub(crate) bytes: u64,
    pub(crate) tier: TierEviction,
}
