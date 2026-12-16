use crate::a::access_error::AccessError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::b::region_backend::RegionBackend;
use crate::a::access_error::AccessError::Backend;
use std::clone::Clone;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering::SeqCst;

impl RegionBackend for MemBackendEmbedding {
    fn len(&self) -> usize {
        self.data.lock().unwrap().len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        dst.copy_from_slice(&self.data.lock().unwrap()[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        self.writes.fetch_add(1, SeqCst);
        if let Some(t) = &self.fail {
            return Err(Backend(t.clone()));
        }
        self.data.lock().unwrap()[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
