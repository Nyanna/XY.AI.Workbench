use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::host_source::HostSource;
use crate::b::region_handle::RegionHandle;
use crate::a::transfer_direction::TransferDirection;
use crate::a::read_gpu::readGpu;
use crate::c::slot_of::slot_of;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;
use crate::b::backend_error_memory::BackendErrorMemory::Transfer;
use cudarc::driver::result::memcpy_htod_async;

impl GpuBackendGpu {
    pub(crate) fn upload(
        &self,
        dst: &RegionHandle,
        src: HostSource<'_>,
    ) -> Result<Event, BackendErrorMemory> {
        let direction = TransferDirection::H2D;
        let guard = readGpu(&self.blocks[slot_of(dst.arena())]);
        let (_, _, addr) = self.resolve(&guard, dst)?;
        let data = src.as_slice();
        if data.len() as u64 > dst.len() {
            return Err(Transfer {
                direction,
                reason: "size mismatch".to_string(),
            });
        }
        self.enqueue(
            direction,
            !data.is_empty(),
            |stream| unsafe { memcpy_htod_async(addr, data, stream) },
        )
    }
}
