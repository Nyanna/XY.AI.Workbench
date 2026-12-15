use crate::h::attached_index::AttachedIndex;
use crate::c::cpu_error::CpuError;
use crate::i::cpu_manager::CpuManager;
use crate::f::file_lazy_index::FileLazyIndex;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::e::lazy_index::LazyIndex;
use std::result::Result;
use std::sync::Arc;
use crate::c::cpu_error::CpuError::IndexOpen;

impl CpuManager {
    /// Opens the index on the first call and returns the same instance afterwards.
    pub(crate) fn index(&self, index: &IndexId) -> Result<Arc<dyn Index>, CpuError> {
        let entry = self.entry(index)?;
        entry.lazy.get().map_err(IndexOpen)
    }
}
