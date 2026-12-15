use crate::b::backend_error_memory::BackendErrorMemory;
use crate::f::copy_stream::CopyStream;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::stream_owner_gpu::StreamOwnerGpu;
use crate::a::transfer_direction::TransferDirection;
use crate::a::lock::lock;
use crate::a::text_gpu::textGpu;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys;
use std::ops::Fn;
use std::ops::FnOnce;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use crate::b::backend_error_memory::BackendErrorMemory::Transfer;
use cudarc::driver::result::DriverError;
use cudarc::driver::sys::CUstream;

impl GpuBackendGpu {
    /// Enqueues `op` on the copy stream and records the covering event under one lock.
    pub(crate) fn enqueue<F>(
        &self,
        direction: TransferDirection,
        active: bool,
        op: F,
    ) -> Result<Event, BackendErrorMemory>
    where
        F: FnOnce(CUstream) -> Result<(), DriverError>,
    {
        let fail = |reason: String| Transfer {
            direction,
            reason,
        };
        let _gate = lock(&self.copy.gate);
        self.ctx.bind_to_thread().map_err(|e| fail(textGpu(e)))?;
        if active {
            op(self.copy.owner.raw).map_err(|e| fail(textGpu(e)))?;
        }
        self.copy.lane.record_event().map_err(|e| fail(e.to_string()))
    }
}
