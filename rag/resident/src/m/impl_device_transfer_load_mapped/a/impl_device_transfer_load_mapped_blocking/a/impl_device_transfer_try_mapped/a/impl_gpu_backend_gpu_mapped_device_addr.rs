use crate::a::arena_kind::ArenaKind;
use crate::a::block::Block;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::read_gpu::readGpu;
use crate::c::slot_of::slot_of;
use std::option::Option;
use crate::a::arena_kind::ArenaKind::MappedHost;

impl GpuBackendGpu {
    /// Device address of the start of the mapped host block.
    pub(crate) fn mapped_device_addr(&self) -> Option<u64> {
        readGpu(&self.blocks[slot_of(MappedHost)]).as_ref().map(|b| b.dev)
    }
}
