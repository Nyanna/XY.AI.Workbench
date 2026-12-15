use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_subengine::MockStreamSubengine;
use std::ops::Drop;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl Drop for MockStreamSubengine {
    fn drop(&mut self) {
        self.live.fetch_sub(1, SeqCst);
    }
}
