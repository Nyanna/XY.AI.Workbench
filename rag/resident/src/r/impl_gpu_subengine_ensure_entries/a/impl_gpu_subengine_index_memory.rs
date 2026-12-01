use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::a::lock::lock;
use std::option::Option;
use std::sync::Arc;

impl GpuSubengine {
    pub(crate) fn index_memory(&self, index: &IndexId) -> Option<Arc<IndexMemory>> {
        lock(&self.indexes).get(index).cloned()
    }
}
