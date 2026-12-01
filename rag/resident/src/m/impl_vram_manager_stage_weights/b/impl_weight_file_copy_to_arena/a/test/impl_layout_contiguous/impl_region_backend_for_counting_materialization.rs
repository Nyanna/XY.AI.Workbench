use crate::a::access_error::AccessError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::counting_materialization::CountingMaterialization;
use crate::b::region_backend::RegionBackend;
use std::convert::Into;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;

impl RegionBackend for CountingMaterialization {
    fn len(&self) -> usize {
        self.data.lock().unwrap().len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if self.fail {
            return Err(AccessError::Backend("boom".into()));
        }
        dst.copy_from_slice(&self.data.lock().unwrap()[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        self.data.lock().unwrap()[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
