use crate::m::gpu_manager::GpuManager;
use crate::f::index_manager::IndexManager;
use crate::h::loaded_queue::LoadedQueue;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct IndexOperations {
    pub(crate) manager: Arc<IndexManager>,
    pub(crate) gpu: Arc<GpuManager>,
    pub(crate) queue: LoadedQueue,
    pub(crate) publish: Mutex<()>,
}

#[cfg(test)]
#[path = "test/index_operations.rs"]
mod tests;
