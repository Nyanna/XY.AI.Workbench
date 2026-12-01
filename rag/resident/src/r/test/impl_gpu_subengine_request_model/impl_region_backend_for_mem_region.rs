use crate::a::access_error::AccessError;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mem_region::MemRegion;
use crate::b::region_backend::RegionBackend;
use crate::a::lock::lock;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;

impl RegionBackend for MemRegion {
    fn len(&self) -> usize {
        lock(&self.bytes).len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        dst.copy_from_slice(&lock(&self.bytes)[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        lock(&self.bytes)[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
