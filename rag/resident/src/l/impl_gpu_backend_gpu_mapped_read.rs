use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::region_handle::RegionHandle;
use std::ptr;
use std::result::Result::Ok;
use std::result::Result;
use std::ptr::copy_nonoverlapping;

impl GpuBackendGpu {
    pub(crate) fn mapped_read(
        &self,
        region: &RegionHandle,
        offset: usize,
        dst: &mut [u8],
    ) -> Result<(), BackendErrorMemory> {
        let (_guard, src) = self.mapped_span(region, offset, dst.len())?;
        if !dst.is_empty() {
            unsafe { copy_nonoverlapping(src, dst.as_mut_ptr(), dst.len()) };
        }
        Ok(())
    }
}
