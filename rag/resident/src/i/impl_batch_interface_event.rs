use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::f::batch_state::BatchState;
use crate::d::event::Event;
use crate::b::batch_error_kernel::BatchErrorKernel::InvalidSpec;
use crate::b::batch_error_kernel::BatchErrorKernel::UnknownBatch;
use std::clone::Clone;
use std::result::Result;
use std::string::ToString;

impl<E: BatchExecutor> BatchInterface<E> {
    /// Normal mode: the batch event. Persistent mode: `InvalidSpec`.
    pub(crate) fn event(&self, id: BatchId) -> Result<Event, BatchErrorKernel> {
        let map = self.lock();
        let state = map.get(&id).ok_or(UnknownBatch(id))?;
        state.event.clone().ok_or_else(|| {
            InvalidSpec("persistent batches have no event".to_string())
        })
    }
}
