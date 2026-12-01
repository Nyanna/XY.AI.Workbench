use crate::b::region_handle::RegionHandle;
use crate::a::write_state::WriteState;

pub(crate) struct WritePointerRegion {
    pub(crate) region: RegionHandle,
    pub(crate) state: WriteState,
}
