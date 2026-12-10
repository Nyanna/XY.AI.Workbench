#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct DriverLauncherGpu {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) owner: Arc<StreamHandle>,
    }
