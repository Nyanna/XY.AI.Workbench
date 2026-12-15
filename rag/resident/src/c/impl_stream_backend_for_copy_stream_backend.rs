use crate::b::copy_stream_backend::CopyStreamBackend;
use crate::a::cu_event_gpu::CuEventGpu;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::stream_backend::StreamBackend;
use crate::a::stream_owner_gpu::StreamOwnerGpu;
use crate::a::text_gpu::textGpu;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys::CUevent_flags_enum as CUevent_flags;
use cudarc::driver::sys;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use cudarc::driver::result::event::create;
use cudarc::driver::result::event::record;

impl StreamBackend for CopyStreamBackend {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        let ctx = &self.owner.ctx;
        ctx.bind_to_thread().map_err(textGpu)?;
        let raw = create(sys::CUevent_flags::CU_EVENT_DISABLE_TIMING)
            .map_err(textGpu)?;
        let event = CuEventGpu {
            ctx: Arc::clone(ctx),
            raw,
        };
        unsafe { record(event.raw, self.owner.raw) }.map_err(textGpu)?;
        Ok(Box::new(event))
    }
}
