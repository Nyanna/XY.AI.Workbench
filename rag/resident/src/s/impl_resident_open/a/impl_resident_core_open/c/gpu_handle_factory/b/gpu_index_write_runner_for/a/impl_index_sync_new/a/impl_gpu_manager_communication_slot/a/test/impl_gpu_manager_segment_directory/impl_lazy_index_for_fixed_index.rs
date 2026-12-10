#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixed_index::FixedIndex;
use crate::d::index::Index;
use crate::e::lazy_index::LazyIndex;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl LazyIndex for FixedIndex {
    fn get(&self) -> Result<Arc<dyn Index>, String> {
        Ok(Arc::clone(&self.0))
    }
}
