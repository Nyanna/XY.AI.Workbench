#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixed_index::FixedIndex;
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
