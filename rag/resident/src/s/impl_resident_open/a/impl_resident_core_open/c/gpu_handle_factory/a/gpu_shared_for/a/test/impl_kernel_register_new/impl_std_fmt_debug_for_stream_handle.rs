use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for StreamHandle {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
            write!(f, "StreamHandle({:p})", self.raw)
        }
}
