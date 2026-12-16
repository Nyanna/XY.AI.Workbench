use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_function_gpu::DriverFunctionGpu;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for DriverFunctionGpu {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "DriverFunction({})", self.symbol)
        }
}
