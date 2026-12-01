use crate::b::region_handle::RegionHandle;
use crate::c::write_pointer_region::WritePointerRegion;
use crate::a::write_state::WriteState;

impl WritePointerRegion {
    pub(crate) fn new(region: RegionHandle) -> WritePointerRegion {
        WritePointerRegion {
            region,
            state: WriteState::new(region.len()),
        }
    }
}
