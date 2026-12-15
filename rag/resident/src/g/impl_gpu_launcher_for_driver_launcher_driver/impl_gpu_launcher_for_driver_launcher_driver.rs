use crate::b::cuda_stream::CudaStreamCuda;
use crate::b::driver_function_driver::DriverFunctionDriver;
use crate::a::driver_launcher_driver::DriverLauncherDriver;
use crate::f::gpu_launcher::GpuLauncher;
use crate::a::kernel_function::KernelFunction;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
use crate::b::stream_backend::StreamBackend;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys;
use libc::c_void;
use std::clone::Clone;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use cudarc::driver::result::launch_kernel;
use cudarc::driver::sys::CUstream;

impl GpuLauncher for DriverLauncherDriver {
    fn launch(
        &self,
        function: &Arc<dyn KernelFunction>,
        lane: &Lane,
        cfg: &LaunchConfig,
        params: &[u8],
    ) -> Result<(), String> {
        let function = function
            .as_any()
            .downcast_ref::<DriverFunctionDriver>()
            .ok_or_else(|| "function was not loaded by the driver loader".to_string())?;
        let stream = lane.stream().ok_or_else(|| "lane has no stream".to_string())?;
        let (ctx, raw_stream) = stream_of(stream)
            .ok_or_else(|| {
                "lane stream was not created by the CUDA backend".to_string()
            })?;
        if ctx.ordinal() != function.context().ordinal() {
            return Err(
                "function and lane stream belong to different devices".to_string(),
            );
        }
        ctx.bind_to_thread().map_err(|e| e.to_string())?;
        let mut block = params.to_vec();
        let mut args = [block.as_mut_ptr().cast::<c_void>()];
        unsafe {
            launch_kernel(
                function.raw(),
                (cfg.grid, 1, 1),
                (cfg.block, 1, 1),
                cfg.dynamic_shared,
                raw_stream,
                &mut args,
            )
        }
            .map_err(|e| e.to_string())
    }
}

/// Context and raw handle of a stream created by this backend; `None` for any other stream.
fn stream_of(
    stream: &dyn StreamBackend,
) -> Option<(Arc<CudaContext>, CUstream)> {
    let cuda = stream.as_any()?.downcast_ref::<CudaStreamCuda>()?;
    Some((Arc::clone(&cuda.owner.ctx), cuda.owner.raw))
}
