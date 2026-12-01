use crate::a::access_error::AccessError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::bytes_struct::Bytes;
use crate::b::region_backend::RegionBackend;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;

impl RegionBackend for Bytes {
    fn len(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        dst.copy_from_slice(&self.0.lock().unwrap()[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        self.0.lock().unwrap()[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
