use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::block::Block;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::b::region_handle::RegionHandle;
use crate::a::transfer_direction::TransferDirection;
use crate::a::read_gpu::readGpu;
use crate::c::slot_of::slot_of;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;
use crate::b::backend_error_memory::BackendErrorMemory::Transfer;
use cudarc::driver::result::memcpy_dtod_async;

impl GpuBackendGpu {
    pub(crate) fn copy_d2d(
        &self,
        src: &RegionHandle,
        dst: &RegionHandle,
        len: u64,
    ) -> Result<Event, BackendErrorMemory> {
        let direction = TransferDirection::D2D;
        if src.arena() == dst.arena() {
            return Err(Transfer {
                direction,
                reason: "same arena".to_string(),
            });
        }
        let (src_slot, dst_slot) = (slot_of(src.arena()), slot_of(dst.arena()));
        let (src_guard, dst_guard);
        if src_slot < dst_slot {
            src_guard = readGpu(&self.blocks[src_slot]);
            dst_guard = readGpu(&self.blocks[dst_slot]);
        } else {
            dst_guard = readGpu(&self.blocks[dst_slot]);
            src_guard = readGpu(&self.blocks[src_slot]);
        }
        let (_, _, src_addr) = self.resolve(&src_guard, src)?;
        let (_, _, dst_addr) = self.resolve(&dst_guard, dst)?;
        if len > src.len() || len > dst.len() {
            return Err(Transfer {
                direction,
                reason: "size mismatch".to_string(),
            });
        }
        self.enqueue(
            direction,
            len > 0,
            |stream| unsafe {
                memcpy_dtod_async(dst_addr, src_addr, len as usize, stream)
            },
        )
    }
}
