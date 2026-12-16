use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::module_owner_gpu::ModuleOwnerGpu;
use cudarc::driver::sys::CUfunction;
use std::string::String;
use std::sync::Arc;

pub(crate) struct DriverFunctionGpu {
        pub(crate) symbol: String,
        pub(crate) raw: CUfunction,
        pub(crate) _module: Arc<ModuleOwnerGpu>,
    }
