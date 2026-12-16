use crate::a::access_error::AccessError;
use crate::c::device_region::DeviceRegion;
use crate::b::device_state::DeviceState;
use crate::b::region_backend::RegionBackend;
use crate::b::out_of_bounds::out_of_bounds;
use crate::a::access_error::AccessError::Backend;
use std::result::Result::Err;
use std::result::Result;

impl RegionBackend for DeviceRegion {
    fn len(&self) -> usize {
        self.len
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        if offset.checked_add(dst.len()).is_none_or(|end| end > self.len) {
            return Err(out_of_bounds(offset, dst.len(), self.len));
        }
        self.state.copy_out(self.dev + offset as u64, dst).map_err(Backend)
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        if offset.checked_add(src.len()).is_none_or(|end| end > self.len) {
            return Err(out_of_bounds(offset, src.len(), self.len));
        }
        self.state.copy_in(self.dev + offset as u64, src).map_err(Backend)
    }
}
