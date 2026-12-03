use crate::a::d_type::DType;
use crate::a::kernel_params::KernelParams;
use crate::d::event::Event;
use crate::e::lane::Lane;
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::DriverLauncherDriver;
use crate::g::kernel_register::KernelRegister;
use crate::h::gpu_kernels::GpuKernels;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

/// Launches `dense_dot` for rows of `dim` values on `lane`. The kernel is compiled per
/// dimension, so only the dimensions listed here have an instance.
pub(crate) fn dense_dot_for_dim(
    dim: usize,
    register: &Arc<KernelRegister>,
    lane: &mut Lane,
    dtype: DType,
    params: &KernelParams,
) -> Result<Event, String> {
    macro_rules! launch_for {
        ($($dim:literal),+) => {
            match dim { $($dim => GpuKernels::<$dim> ::new(Arc::clone(register),
            Arc::new(DriverLauncherDriver)).dense_dot(lane, dtype, params, 0),)+ _ =>
            return Err(format!("no dense scoring kernel is built for rows of {dim} values")),
            }
        };
    }
    launch_for!(8, 16, 32, 64, 128, 256, 384, 512, 768, 1024, 1536, 2048, 3072, 4096)
        .map_err(|e| format!("dense_dot: {e:?}"))
}
