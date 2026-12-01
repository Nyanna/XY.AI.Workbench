use crate::h::attached_index::AttachedIndex;
use crate::i::cpu_manager::CpuManager;
use crate::a::index_id::IndexId;
use crate::a::lock::lock;
use std::option::Option;

impl CpuManager {
    /// Byte size of one index vector (`dimension * 2`), if the index is attached.
    pub(crate) fn vector_bytes(&self, index: &IndexId) -> Option<usize> {
        lock(&self.attached).get(index).map(|e| e.vector_bytes)
    }
}
