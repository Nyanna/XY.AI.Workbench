use crate::a::access_error::AccessError;
use crate::a::host_buffer::HostBuffer;
use crate::b::region_backend::RegionBackend;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;

impl RegionBackend for HostBuffer {
    fn len(&self) -> usize {
        self.len
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        let r = self.range(offset, dst.len())?;
        dst.copy_from_slice(&self.lock()[r]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        let r = self.range(offset, src.len())?;
        self.lock()[r].copy_from_slice(src);
        Ok(())
    }
}
