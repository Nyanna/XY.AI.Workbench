use std::ptr::copy_nonoverlapping;
use crate::a::access_error::AccessError;
use crate::a::host_region::HostRegion;
use crate::b::region_backend::RegionBackend;
use crate::a::lock::lock;
use crate::b::out_of_bounds::out_of_bounds;
use std::option::Option::Some;
use std::ptr;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl RegionBackend for HostRegion {
    fn len(&self) -> usize {
        self.len
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        let Some(base) = self.ptr else {
            return Err(out_of_bounds(offset, dst.len(), 0));
        };
        if offset.checked_add(dst.len()).is_none_or(|end| end > self.len) {
            return Err(out_of_bounds(offset, dst.len(), self.len));
        }
        let _guard = lock(&self.access);
        unsafe {
            copy_nonoverlapping(
                base.as_ptr().add(offset),
                dst.as_mut_ptr(),
                dst.len(),
            )
        };
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        let Some(base) = self.ptr else {
            return Err(out_of_bounds(offset, src.len(), 0));
        };
        if offset.checked_add(src.len()).is_none_or(|end| end > self.len) {
            return Err(out_of_bounds(offset, src.len(), self.len));
        }
        let _guard = lock(&self.access);
        unsafe {
            copy_nonoverlapping(src.as_ptr(), base.as_ptr().add(offset), src.len())
        };
        Ok(())
    }
}
