use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_event::DriverEvent;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_stream::DriverStream;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::stream_backend::StreamBackend;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::text_gpu_kernel::textGpuKernel;
use cudarc::driver::result::event::create;
use cudarc::driver::result::event::record;
use cudarc::driver::sys::CUevent_flags_enum as CUevent_flags;
use std::boxed::Box;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl StreamBackend for DriverStream {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
            let ctx = &self.owner.ctx;
            ctx.bind_to_thread().map_err(textGpuKernel)?;
            let raw = create(CUevent_flags::CU_EVENT_DISABLE_TIMING)
                .map_err(textGpuKernel)?;
            let event = DriverEvent {
                ctx: Arc::clone(ctx),
                raw,
            };
            unsafe { record(event.raw, self.owner.raw) }.map_err(textGpuKernel)?;
            Ok(Box::new(event))
        }
}
