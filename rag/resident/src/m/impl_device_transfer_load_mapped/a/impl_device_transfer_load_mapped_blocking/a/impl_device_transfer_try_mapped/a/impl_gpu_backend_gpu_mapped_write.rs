use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::region_handle::RegionHandle;
use std::ptr;
use std::result::Result::Ok;
use std::result::Result;
use std::ptr::copy_nonoverlapping;

impl GpuBackendGpu {
    pub(crate) fn mapped_write(
        &self,
        region: &RegionHandle,
        offset: usize,
        src: &[u8],
    ) -> Result<(), BackendErrorMemory> {
        let (_guard, dst) = self.mapped_span(region, offset, src.len())?;
        if !src.is_empty() {
            unsafe { copy_nonoverlapping(src.as_ptr(), dst, src.len()) };
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_backend_gpu_mapped_write.rs"]
mod tests;
