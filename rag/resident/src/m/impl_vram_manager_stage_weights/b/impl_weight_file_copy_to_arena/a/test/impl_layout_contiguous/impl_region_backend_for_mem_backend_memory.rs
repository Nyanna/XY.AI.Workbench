use crate::a::access_error::AccessError;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::mem_backend_memory::MemBackendMemory;
use crate::b::region_backend::RegionBackend;
use std::clone::Clone;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;

impl RegionBackend for MemBackendMemory {
    fn len(&self) -> usize {
        self.bytes.lock().unwrap().len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(t) = &self.fail {
            return Err(AccessError::Backend(t.clone()));
        }
        let b = self.bytes.lock().unwrap();
        dst.copy_from_slice(&b[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(t) = &self.fail {
            return Err(AccessError::Backend(t.clone()));
        }
        let mut b = self.bytes.lock().unwrap();
        b[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
