use crate::a::driver_launcher_driver::DriverLauncherDriver;
use crate::a::driver_write_launcher::DriverWriteLauncher;
use crate::c::gpu_kernel::GpuKernel;
use crate::f::gpu_launcher::GpuLauncher;
use crate::e::lane::Lane;
use crate::a::launch_config::LaunchConfig;
use crate::a::lib_tensor::LibTensor;
use crate::b::write_kernel_args::WriteKernelArgs;
use crate::f::write_kernel_launcher::WriteKernelLauncher;
use crate::b::lib_tensor_device_addr::lib_tensor_device_addr;
use crate::g::impl_write_kernel_launcher_for_driver_write_launcher::a::write_kernel_params::write_kernel_params;
use std::convert::TryFrom;
use std::result::Result;
use std::string::String;

impl WriteKernelLauncher for DriverWriteLauncher {
    fn launch(
        &self,
        lane: &Lane,
        kernel: &GpuKernel,
        args: &WriteKernelArgs,
        result: &LibTensor,
    ) -> Result<(), String> {
        let params = write_kernel_params(lib_tensor_device_addr(result)?, args)?;
        let grid = u32::try_from(args.num_vectors)
            .map_err(|_| format!("{} vectors exceed one launch", args.num_vectors))?;
        let cfg = LaunchConfig { grid, block: 32, dynamic_shared: 0 };
        DriverLauncherDriver.launch(&kernel.function, lane, &cfg, &params)
    }
}
