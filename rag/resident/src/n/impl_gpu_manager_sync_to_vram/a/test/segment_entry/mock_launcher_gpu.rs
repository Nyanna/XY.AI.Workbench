#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::call_gpu::CallGpu;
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
