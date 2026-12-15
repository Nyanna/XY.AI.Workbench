use crate::a::claimed::CLAIMED;
use crate::a::completed::COMPLETED;
use crate::b::complete_error::CompleteError;
use crate::d::completion_notifier::CompletionNotifier;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
use crate::a::lock::lock;
use log::debug;
use log::warn;
use std::cmp::PartialEq;
use std::mem::drop;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use crate::a::task_state::TaskState::Claimed;
use crate::a::task_state::TaskState::Completed;
use crate::b::complete_error::CompleteError::NotClaimed;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Release;

impl<D, T, E> Task<D, T, E> {
    pub(crate) fn complete(&self, result: Result<T, E>) -> Result<(), CompleteError> {
        let guard = lock(&self.inner.payload);
        let observed = self.state();
        if observed != Claimed {
            warn!("complete rejected: task is {observed:?}, expected Claimed");
            if observed == Completed {
                debug_assert!(false, "task completed more than once");
            }
            return Err(NotClaimed(observed));
        }
        if self.inner.result.set(result).is_err() {
            warn!("complete rejected: result already set by a concurrent completion");
            debug_assert!(false, "task completed more than once");
            return Err(NotClaimed(Completed));
        }
        if let Err(raw) = self
            .inner
            .state
            .compare_exchange(CLAIMED, COMPLETED, Release, Acquire)
        {
            return Err(NotClaimed(TaskState::from_raw(raw)));
        }
        drop(guard);
        self.inner.notifier.notify_all();
        debug!("task completed");
        Ok(())
    }
}
