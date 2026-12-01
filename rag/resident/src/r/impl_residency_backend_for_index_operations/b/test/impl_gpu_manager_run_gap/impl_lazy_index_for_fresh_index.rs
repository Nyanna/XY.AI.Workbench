use crate::a::d_type::DType;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fresh_index::FreshIndex;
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
