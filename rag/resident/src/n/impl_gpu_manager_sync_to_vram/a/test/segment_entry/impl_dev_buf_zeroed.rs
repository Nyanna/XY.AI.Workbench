#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;
use cudarc::driver::CudaContext;
use std::sync::Arc;

impl DevBuf {
    pub(crate) fn zeroed(ctx: &Arc<CudaContext>, bytes: usize) -> DevBuf {
            DevBuf::from_slice(ctx, &vec![0u8; bytes])
        }
}
