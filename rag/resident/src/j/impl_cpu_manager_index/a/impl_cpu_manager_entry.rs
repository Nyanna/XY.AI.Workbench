use crate::c::cpu_error::CpuError::UnknownIndex;
use crate::h::attached_index::AttachedIndex;
use crate::c::cpu_error::CpuError;
use crate::i::cpu_manager::CpuManager;
use crate::a::index_id::IndexId;
use crate::a::lock::lock;
use std::clone::Clone;
use std::result::Result;
use std::sync::Arc;

impl CpuManager {
    pub(crate) fn entry(&self, index: &IndexId) -> Result<Arc<AttachedIndex>, CpuError> {
        lock(&self.attached)
            .get(index)
            .cloned()
            .ok_or_else(|| UnknownIndex(index.clone()))
    }
}
