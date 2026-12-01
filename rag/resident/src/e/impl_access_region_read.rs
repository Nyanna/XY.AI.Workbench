use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::region_backend::RegionBackend;
use std::result::Result::Ok;
use std::result::Result;

impl AccessRegion {
    /// Reads `dst.len()` bytes starting at `offset` into `dst`.
    pub(crate) fn read(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        if self.check_range(offset, dst.len())? {
            self.backend.read_raw(offset, dst)
        } else {
            Ok(())
        }
    }
}
