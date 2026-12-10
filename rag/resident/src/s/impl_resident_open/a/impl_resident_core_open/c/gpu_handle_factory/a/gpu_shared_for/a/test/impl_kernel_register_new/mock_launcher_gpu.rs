#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::call_gpu::CallGpu;
use std::default::Default;
use std::option::Option;
use std::string::String;
use std::sync::Mutex as StdMutex;
use std::sync::Mutex;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct MockLauncherGpu {
    pub(crate) calls: StdMutex<Vec<CallGpu>>,
    pub(crate) fail: StdMutex<Option<String>>,
}
