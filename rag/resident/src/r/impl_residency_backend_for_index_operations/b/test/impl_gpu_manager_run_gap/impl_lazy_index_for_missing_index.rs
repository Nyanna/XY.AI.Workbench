use crate::d::index::Index;
use crate::e::lazy_index::LazyIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::missing_index::MissingIndex;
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
