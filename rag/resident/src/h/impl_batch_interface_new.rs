use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::f::batch_state::BatchState;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

impl<E: BatchExecutor> BatchInterface<E> {
    pub(crate) fn new(executor: E) -> Self {
        BatchInterface { executor, batches: Mutex::new(HashMap::new()), next_id: AtomicU64::new(1) }
    }
}
