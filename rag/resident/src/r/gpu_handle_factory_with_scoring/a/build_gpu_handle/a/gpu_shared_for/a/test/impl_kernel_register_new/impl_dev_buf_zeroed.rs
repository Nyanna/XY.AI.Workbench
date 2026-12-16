use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use cudarc::driver::CudaContext;
use std::sync::Arc;

impl DevBuf {
    pub(crate) fn zeroed(ctx: &Arc<CudaContext>, bytes: usize) -> DevBuf {
            DevBuf::from_slice(ctx, &vec![0u8; bytes])
        }
}
