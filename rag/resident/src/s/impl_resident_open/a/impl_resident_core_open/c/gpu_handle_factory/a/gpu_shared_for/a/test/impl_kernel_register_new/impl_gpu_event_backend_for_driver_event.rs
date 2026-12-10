#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_event::DriverEvent;
use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::text_gpu_kernel::textGpuKernel;
use cudarc::driver::result as drv;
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
            match unsafe { drv::event::query(self.raw) } {
                Ok(()) => Ok(true),
                Err(e) if e.0 == sys::CUresult::CUDA_ERROR_NOT_READY => Ok(false),
                Err(e) => Err(textGpuKernel(e)),
            }
        }

    fn synchronize(&self) -> Result<(), String> {
            self.ctx.bind_to_thread().map_err(textGpuKernel)?;
            unsafe { drv::event::synchronize(self.raw) }.map_err(textGpuKernel)
        }
}
