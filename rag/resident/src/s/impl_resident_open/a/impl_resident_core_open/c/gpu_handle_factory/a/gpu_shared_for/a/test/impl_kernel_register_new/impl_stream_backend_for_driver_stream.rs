#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_event::DriverEvent;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_stream::DriverStream;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::stream_backend::StreamBackend;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::text_gpu_kernel::textGpuKernel;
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

impl StreamBackend for DriverStream {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
            let ctx = &self.owner.ctx;
            ctx.bind_to_thread().map_err(textGpuKernel)?;
            let raw = drv::event::create(sys::CUevent_flags::CU_EVENT_DISABLE_TIMING)
                .map_err(textGpuKernel)?;
            let event = DriverEvent {
                ctx: Arc::clone(ctx),
                raw,
            };
            unsafe { drv::event::record(event.raw, self.owner.raw) }.map_err(textGpuKernel)?;
            Ok(Box::new(event))
        }
}
