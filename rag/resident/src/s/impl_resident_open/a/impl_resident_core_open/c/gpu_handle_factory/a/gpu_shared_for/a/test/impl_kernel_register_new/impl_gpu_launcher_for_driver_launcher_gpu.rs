#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_function_gpu::DriverFunctionGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_launcher_gpu::DriverLauncherGpu;
use crate::f::gpu_launcher::GpuLauncher;
use crate::a::kernel_function::KernelFunction;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::text_gpu_kernel::textGpuKernel;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use libc::c_void;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl GpuLauncher for DriverLauncherGpu {
    fn launch(
            &self,
            function: &Arc<dyn KernelFunction>,
            _lane: &Lane,
            cfg: &LaunchConfig,
            params: &[u8],
        ) -> Result<(), String> {
            let f = function
                .as_any()
                .downcast_ref::<DriverFunctionGpu>()
                .ok_or_else(|| "function was not loaded by this driver".to_string())?;
            self.ctx.bind_to_thread().map_err(textGpuKernel)?;
            let mut bytes = params.to_vec();
            let mut args = [bytes.as_mut_ptr().cast::<c_void>()];
            unsafe {
                drv::launch_kernel(
                    f.raw,
                    (cfg.grid, 1, 1),
                    (cfg.block, 1, 1),
                    cfg.dynamic_shared,
                    self.owner.raw,
                    &mut args,
                )
            }
                .map_err(textGpuKernel)
        }
}
