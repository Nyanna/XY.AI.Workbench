use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;

pub(crate) struct RetiredTable {
    pub(crate) region: RegionHandle,
    pub(crate) retire_epoch: Epoch,
}
