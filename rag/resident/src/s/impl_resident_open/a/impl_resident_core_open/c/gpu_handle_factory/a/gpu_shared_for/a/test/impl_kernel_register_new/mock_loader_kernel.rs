use crate::a::compute_capability::ComputeCapability;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::load_fn::LoadFn;
use std::boxed::Box;
use std::option::Option;
use std::sync::atomic::AtomicUsize;

pub(crate) struct MockLoaderKernel {
    pub(crate) cc: Option<ComputeCapability>,
    pub(crate) calls: AtomicUsize,
    pub(crate) f: Box<LoadFn>,
}
