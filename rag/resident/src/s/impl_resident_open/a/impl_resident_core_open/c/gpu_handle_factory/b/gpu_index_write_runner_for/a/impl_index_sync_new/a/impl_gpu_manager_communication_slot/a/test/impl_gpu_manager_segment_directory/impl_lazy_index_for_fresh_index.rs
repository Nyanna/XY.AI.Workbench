use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fresh_index::FreshIndex;
use crate::d::index::Index;
use crate::e::lazy_index::LazyIndex;
use crate::d::reference_index::ReferenceIndex;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl LazyIndex for FreshIndex {
    fn get(&self) -> Result<Arc<dyn Index>, String> {
        Ok(ReferenceIndex::new_shared(DType::F32) as Arc<dyn Index>)
    }
}
