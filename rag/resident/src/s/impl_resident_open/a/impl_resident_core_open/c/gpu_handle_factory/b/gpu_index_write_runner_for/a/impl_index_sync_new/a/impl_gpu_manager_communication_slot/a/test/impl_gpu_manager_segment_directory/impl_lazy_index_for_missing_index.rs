use crate::d::index::Index;
use crate::e::lazy_index::LazyIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::missing_index::MissingIndex;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl LazyIndex for MissingIndex {
    fn get(&self) -> Result<Arc<dyn Index>, String> {
        Err("index is not available".to_string())
    }
}
