use crate::c::access_region::AccessRegion;
use crate::b::region_backend::RegionBackend;

impl AccessRegion {
    pub(crate) fn len(&self) -> usize {
        self.backend.len()
    }
}
