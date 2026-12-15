use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::f::batch_state::BatchState;
use crate::a::progress_counter::ProgressCounter;
use std::cmp::Ord;
use std::convert::From;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::batch_error_kernel::BatchErrorKernel::UnknownBatch;
use crate::b::batch_mode::BatchMode::Normal;
use crate::b::batch_mode::BatchMode::Persistent;

impl<E: BatchExecutor> BatchInterface<E> {
    pub(crate) fn progress(&self, id: BatchId) -> Result<u64, BatchErrorKernel> {
        let mut map = self.lock();
        let state = map.get_mut(&id).ok_or(UnknownBatch(id))?;
        let total = u64::from(state.spec.query_count);
        let current = match &state.mode {
            Normal => u64::from(state.queries_done),
            Persistent { counter } => counter.load(),
        };
        state.reported = state.reported.max(current.min(total)).min(total);
        Ok(state.reported)
    }
}
