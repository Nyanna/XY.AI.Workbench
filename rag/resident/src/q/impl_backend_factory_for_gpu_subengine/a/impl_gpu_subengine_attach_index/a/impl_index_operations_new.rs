use crate::m::gpu_manager::GpuManager;
use crate::f::index_manager::IndexManager;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use std::sync::Arc;
use std::sync::Mutex;

impl IndexOperations {
    pub(crate) fn new(
        manager: Arc<IndexManager>,
        gpu: Arc<GpuManager>,
        queue: LoadedQueue,
    ) -> IndexOperations {
        IndexOperations {
            manager,
            gpu,
            queue,
            publish: Mutex::new(()),
        }
    }
}
