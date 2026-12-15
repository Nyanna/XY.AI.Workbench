use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::module_owner_gpu::ModuleOwnerGpu;
use cudarc::driver::sys;
use std::string::String;
use std::sync::Arc;
use cudarc::driver::sys::CUfunction;

pub(crate) struct DriverFunctionGpu {
        pub(crate) symbol: String,
        pub(crate) raw: CUfunction,
        pub(crate) _module: Arc<ModuleOwnerGpu>,
    }
