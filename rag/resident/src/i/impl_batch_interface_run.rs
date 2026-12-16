use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::f::batch_executor::BatchExecutor;
use crate::a::batch_id::BatchId;
use crate::c::batch_inputs::BatchInputs;
use crate::g::batch_interface::BatchInterface;
use crate::e::batch_spec::BatchSpec;
use crate::f::batch_state::BatchState;
use crate::b::event_signal::EventSignal;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::range_cursor::RangeCursor;
use crate::b::batch_error_kernel::BatchErrorKernel::AlreadyFinished;
use crate::b::batch_error_kernel::BatchErrorKernel::Busy;
use crate::b::batch_error_kernel::BatchErrorKernel::Executor;
use crate::b::batch_error_kernel::BatchErrorKernel::NeedsRanges;
use crate::b::batch_error_kernel::BatchErrorKernel::UnknownBatch;
use crate::a::launch_outcome::LaunchOutcome::Hits;
use crate::a::launch_outcome::LaunchOutcome::Partial;
use std::clone::Clone;
use std::cmp::Ord;
use std::convert::From;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;

impl<E: BatchExecutor> BatchInterface<E> {
    pub(crate) fn run(&self, id: BatchId, inputs: &BatchInputs) -> Result<RunOutcome, BatchErrorKernel> {
        let (spec, first, mut cursors, done) = {
            let mut map = self.lock();
            let state = map.get_mut(&id).ok_or(UnknownBatch(id))?;
            if state.running {
                return Err(Busy);
            }
            if state.finished {
                return Err(AlreadyFinished);
            }
            if state.fresh_start >= state.ranges.len() {
                return Err(NeedsRanges);
            }
            state.running = true;
            (
                Arc::clone(&state.spec),
                state.fresh_start,
                state.ranges[state.fresh_start..].to_vec(),
                state.queries_done,
            )
        };

        let result = catch_unwind(AssertUnwindSafe(|| {
            self.executor.launch(id, &spec, inputs, done, &mut cursors)
        }));
        let result = match result {
            Ok(r) => r,
            Err(_) => Err("executor panicked".to_string()),
        };

        let mut map = self.lock();
        let state = map.get_mut(&id).ok_or(UnknownBatch(id))?;
        state.running = false;
        let outcome = result.map_err(Executor)?;

        let end = first + cursors.len();
        state.ranges[first..end].copy_from_slice(&cursors);
        state.fresh_start = state.ranges.len();
        let total = state.spec.query_count;
        match outcome {
            Hits { hits } => {
                state.finished = true;
                state.queries_done = total;
                state.reported = u64::from(total);
                if let Some(signal) = &state.signal {
                    signal.signal();
                }
                Ok(Hits { hits })
            }
            Partial { queries_done, hits } => {
                let clamped = queries_done.min(total).max(state.queries_done);
                state.queries_done = clamped;
                state.reported = state.reported.max(u64::from(clamped));
                Ok(Partial { queries_done: clamped, hits })
            }
        }
    }
}

pub(crate) type RunOutcome = LaunchOutcome;
