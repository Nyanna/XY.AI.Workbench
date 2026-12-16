use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct DriverLauncherGpu {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) owner: Arc<StreamHandle>,
    }
