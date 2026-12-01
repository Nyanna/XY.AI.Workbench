use crate::b::region_handle::RegionHandle;
use crate::c::write_pointer_region::WritePointerRegion;

impl WritePointerRegion {
    pub(crate) fn region(&self) -> RegionHandle {
        self.region
    }
}
