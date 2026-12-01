use crate::m::gpu_manager::GpuManager;
use crate::n::index_operations::IndexOperations;
use std::sync::Arc;

/// Memory manager and coordinator of one attached index.
pub(crate) struct IndexMemory {
    pub(crate) gpu: Arc<GpuManager>,
    pub(crate) ops: Arc<IndexOperations>,
}
