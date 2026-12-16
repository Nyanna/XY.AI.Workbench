use cudarc::driver::result::event::query as event_query;
use cudarc::driver::result::event::synchronize as event_synchronize;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_event::DriverEvent;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::text_gpu_kernel::textGpuKernel;
use cudarc::driver::result;
use cudarc::driver::sys::cudaError_enum as CUresult;
use cudarc::driver::sys;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl GpuEventBackend for DriverEvent {
    fn query(&self) -> Result<bool, String> {
            self.ctx.bind_to_thread().map_err(textGpuKernel)?;
            match unsafe { event_query(self.raw) } {
                Ok(()) => Ok(true),
                Err(e) if e.0 == CUresult::CUDA_ERROR_NOT_READY => Ok(false),
                Err(e) => Err(textGpuKernel(e)),
            }
        }

    fn synchronize(&self) -> Result<(), String> {
            self.ctx.bind_to_thread().map_err(textGpuKernel)?;
            unsafe { event_synchronize(self.raw) }.map_err(textGpuKernel)
        }
}
