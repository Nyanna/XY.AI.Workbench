use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::f::batch_state::BatchState;
use crate::c::range_cursor::RangeCursor;
use crate::b::region_handle::RegionHandle;
use crate::c::used_range::UsedRange;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl<E: BatchExecutor> BatchInterface<E> {
    pub(crate) fn end(&self, id: BatchId) -> Result<Vec<UsedRange>, BatchErrorKernel> {
        let mut map = self.lock();
        match map.get(&id) {
            None => return Err(BatchErrorKernel::UnknownBatch(id)),
            Some(state) if state.running => return Err(BatchErrorKernel::Busy),
            Some(_) => {}
        }
        let state = map.remove(&id).ok_or(BatchErrorKernel::UnknownBatch(id))?;
        Ok(state
            .ranges
            .iter()
            .map(|c| UsedRange { region: c.region(), used: c.used() })
            .collect())
    }
}
