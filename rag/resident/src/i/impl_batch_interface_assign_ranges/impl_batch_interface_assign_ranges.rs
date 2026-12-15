use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::f::batch_state::BatchState;
use crate::c::range_cursor::RangeCursor;
use crate::b::region_handle::RegionHandle;
use std::iter::Extend;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::batch_error_kernel::BatchErrorKernel::AlreadyFinished;
use crate::b::batch_error_kernel::BatchErrorKernel::Busy;
use crate::b::batch_error_kernel::BatchErrorKernel::UnknownBatch;

impl<E: BatchExecutor> BatchInterface<E> {
    pub(crate) fn assign_ranges(&self, id: BatchId, ranges: &[RegionHandle]) -> Result<(), BatchErrorKernel> {
        let mut map = self.lock();
        let state = map.get_mut(&id).ok_or(UnknownBatch(id))?;
        if state.running {
            return Err(Busy);
        }
        if state.finished {
            return Err(AlreadyFinished);
        }
        state.ranges.extend(ranges.iter().copied().map(RangeCursor::new));
        Ok(())
    }
}
