use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_subengine::MockStreamSubengine;
use std::ops::Drop;
use std::sync::atomic::Ordering::SeqCst;

impl Drop for MockStreamSubengine {
    fn drop(&mut self) {
        self.live.fetch_sub(1, SeqCst);
    }
}
