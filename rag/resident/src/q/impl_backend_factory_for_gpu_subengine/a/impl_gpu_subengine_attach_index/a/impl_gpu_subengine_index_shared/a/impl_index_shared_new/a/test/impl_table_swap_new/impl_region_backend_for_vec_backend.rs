use crate::a::access_error::AccessError;
use crate::b::region_backend::RegionBackend;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::vec_backend::VecBackend;
use crate::a::lock::lock;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Ok;
use std::result::Result;

impl RegionBackend for VecBackend {
    fn len(&self) -> usize {
        lock(&self.data).len()
    }

    fn read_raw(&self, offset: usize, dst: &mut [u8]) -> Result<(), AccessError> {
        dst.copy_from_slice(&lock(&self.data)[offset..offset + dst.len()]);
        Ok(())
    }

    fn write_raw(&self, offset: usize, src: &[u8]) -> Result<(), AccessError> {
        lock(&self.data)[offset..offset + src.len()].copy_from_slice(src);
        Ok(())
    }
}
