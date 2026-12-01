use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::f::batch_state::BatchState;
use std::collections::HashMap;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::MutexGuard;

impl<E: BatchExecutor> BatchInterface<E> {
    pub(crate) fn lock(&self) -> MutexGuard<'_, HashMap<BatchId, BatchState>> {
        match self.batches.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}
