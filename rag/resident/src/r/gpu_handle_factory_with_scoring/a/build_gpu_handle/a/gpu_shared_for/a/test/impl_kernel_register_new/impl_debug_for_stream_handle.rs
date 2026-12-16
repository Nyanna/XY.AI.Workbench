use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for StreamHandle {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "StreamHandle({:p})", self.raw)
        }
}
