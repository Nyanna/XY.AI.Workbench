use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::f::batch_state::BatchState;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

pub(crate) struct BatchInterface<E: BatchExecutor> {
    pub(crate) executor: E,
    pub(crate) batches: Mutex<HashMap<BatchId, BatchState>>,
    pub(crate) next_id: AtomicU64,
}
