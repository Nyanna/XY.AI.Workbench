use crate::h::attached_index::AttachedIndex;
use crate::i::cpu_manager::CpuManager;
use crate::a::index_id::IndexId;
use crate::g::index_residency::IndexResidency;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

impl CpuManager {
    pub(crate) fn residency(&self, index: &IndexId) -> Option<Arc<IndexResidency>> {
        lock(&self.attached).get(index).map(|e| Arc::clone(&e.residency))
    }
}
