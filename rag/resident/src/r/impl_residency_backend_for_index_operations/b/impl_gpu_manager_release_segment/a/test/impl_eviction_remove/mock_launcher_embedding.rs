use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::call_embedding::CallEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::log_embedding::LogEmbedding;
use std::option::Option;
use std::string::String;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockLauncherEmbedding {
    pub(crate) calls: Mutex<Vec<CallEmbedding>>,
    pub(crate) fail: Option<String>,
    pub(crate) log: LogEmbedding,
}
