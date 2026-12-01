use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use std::clone::Clone;

impl IndexOperations {
    fn loaded_queue(&self) -> LoadedQueue {
        self.queue.clone()
    }
}
