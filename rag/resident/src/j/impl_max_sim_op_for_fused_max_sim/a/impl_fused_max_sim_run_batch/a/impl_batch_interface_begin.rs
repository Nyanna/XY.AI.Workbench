use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::g::batch_interface::BatchInterface;
use crate::b::batch_mode::BatchMode;
use crate::e::batch_spec::BatchSpec;
use crate::f::batch_state::BatchState;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::c::range_cursor::RangeCursor;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::b::batch_error_kernel::BatchErrorKernel::InvalidSpec;
use crate::b::batch_mode::BatchMode::Normal;
use crate::b::batch_mode::BatchMode::Persistent;
use std::sync::atomic::Ordering::SeqCst;

impl<E: BatchExecutor> BatchInterface<E> {
    pub(crate) fn begin(&self, spec: BatchSpec, mode: BatchMode) -> Result<BatchId, BatchErrorKernel> {
        if spec.query_count == 0 {
            return Err(InvalidSpec("query_count must be greater than zero".to_string()));
        }
        let (event, signal) = match mode {
            Normal => {
                let (event, signal) = Event::cpu();
                (Some(event), Some(signal))
            }
            Persistent { .. } => (None, None),
        };
        let state = BatchState {
            spec: Arc::new(spec),
            mode,
            event,
            signal,
            ranges: Vec::new(),
            fresh_start: 0,
            queries_done: 0,
            reported: 0,
            running: false,
            finished: false,
        };
        let mut map = self.lock();
        let id = BatchId(self.next_id.fetch_add(1, SeqCst));
        map.insert(id, state);
        Ok(id)
    }
}

#[cfg(test)]
#[path = "test/impl_batch_interface_begin.rs"]
mod tests;
