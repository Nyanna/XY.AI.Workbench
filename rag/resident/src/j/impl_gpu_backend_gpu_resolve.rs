use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::region_handle::RegionHandle;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl GpuBackendGpu {
    /// Validates liveness and bounds of `handle` against the arena block in `slot`.
    pub(crate) fn resolve<'a>(
        &self,
        slot: &'a Option<Block>,
        handle: &RegionHandle,
    ) -> Result<(RegionHandle, &'a Block, u64), BackendErrorMemory> {
        let allocator = self
            .allocators
            .allocator_for(handle)
            .map_err(|_| BackendErrorMemory::StaleRegion)?;
        if !allocator.is_live(handle) {
            return Err(BackendErrorMemory::StaleRegion);
        }
        let block = slot.as_ref().ok_or(BackendErrorMemory::StaleRegion)?;
        let end = handle
            .offset()
            .checked_add(handle.len())
            .ok_or(BackendErrorMemory::StaleRegion)?;
        if end > block.len {
            return Err(BackendErrorMemory::StaleRegion);
        }
        let addr = block
            .dev
            .checked_add(handle.offset())
            .ok_or(BackendErrorMemory::StaleRegion)?;
        Ok((*handle, block, addr))
    }
}
