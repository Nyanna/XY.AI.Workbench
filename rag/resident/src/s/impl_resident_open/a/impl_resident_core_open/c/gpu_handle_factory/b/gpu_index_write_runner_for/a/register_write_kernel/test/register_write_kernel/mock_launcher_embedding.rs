#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::call_embedding::CallEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::log_embedding::LogEmbedding;
use std::option::Option;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockLauncherEmbedding {
    pub(crate) calls: Mutex<Vec<CallEmbedding>>,
    pub(crate) fail: Option<String>,
    pub(crate) log: LogEmbedding,
}
