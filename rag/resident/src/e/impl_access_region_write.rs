use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::region_backend::RegionBackend;
use std::result::Result::Ok;
use std::result::Result;

impl AccessRegion {
    /// Writes `src.len()` bytes into the region starting at `offset`.
    pub(crate) fn write(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        if self.check_range(offset, src.len())? {
            self.backend.write_raw(offset, src)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
#[path = "test/impl_access_region_write.rs"]
mod tests;
