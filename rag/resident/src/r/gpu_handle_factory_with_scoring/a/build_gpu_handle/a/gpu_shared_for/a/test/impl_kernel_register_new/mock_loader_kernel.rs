use crate::a::compute_capability::ComputeCapability;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::load_fn::LoadFn;
use std::boxed::Box;
use std::option::Option;
use std::sync::atomic::AtomicUsize;

pub(crate) struct MockLoaderKernel {
    pub(crate) cc: Option<ComputeCapability>,
    pub(crate) calls: AtomicUsize,
    pub(crate) f: Box<LoadFn>,
}
