use crate::d::event::Event;
use crate::b::region_handle::RegionHandle;

pub(crate) struct Pending {
    pub(crate) region: RegionHandle,
    pub(crate) event: Event,
}
