use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::b::region_handle::RegionHandle;
use crate::a::transfer_direction::TransferDirection;
use crate::a::read_gpu::readGpu;
use crate::c::slot_of::slot_of;
use cudarc::driver::sys;
use libc::c_void;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;
use crate::b::backend_error_memory::BackendErrorMemory::Transfer;
use cudarc::driver::sys::cuMemcpyDtoHAsync_v2;

impl GpuBackendGpu {
    pub(crate) fn download(
        &self,
        src: &RegionHandle,
        dst: &PinnedBuffer,
    ) -> Result<Event, BackendErrorMemory> {
        let direction = TransferDirection::D2H;
        let guard = readGpu(&self.blocks[slot_of(src.arena())]);
        let (_, _, addr) = self.resolve(&guard, src)?;
        if dst.len() as u64 > src.len() {
            return Err(Transfer {
                direction,
                reason: "size mismatch".to_string(),
            });
        }
        let (host, len) = (dst.ptr.as_ptr().cast::<c_void>(), dst.len());
        self.enqueue(
            direction,
            len > 0,
            |stream| unsafe {
                cuMemcpyDtoHAsync_v2(host, addr, len, stream).result()
            },
        )
    }
}
