use crate::a::adapter_error::AdapterError;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::a::device_block::DeviceBlock;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::layout::Layout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::a::read_gpu::readGpu;
use crate::c::slot_of::slot_of;
use crate::k::impl_gpu_backend_gpu_wrap_tensor::a::wrap_region::wrap_region::wrap_region;
use std::result::Result::Ok;
use std::result::Result;

impl GpuBackendGpu {
    /// Wraps a live region as a library tensor.
    ///
    /// # Safety
    /// The tensor and all its views must be gone before `shutdown` or drop of the backend.
    pub(crate) unsafe fn wrap_tensor(
        &self,
        region: &RegionHandle,
        layout: &Layout,
    ) -> Result<LibTensor, BackendErrorMemory> {
        let guard = readGpu(&self.blocks[slot_of(region.arena())]);
        let (base_addr, len_bytes) = {
            let (_, block, _) = self.resolve(&guard, region)?;
            (block.dev, block.len)
        };
        let block = DeviceBlock {
            device: self.candle_device()?,
            base_addr,
            len_bytes,
        };
        Ok(wrap_region(&block, region, layout)?)
    }
}
