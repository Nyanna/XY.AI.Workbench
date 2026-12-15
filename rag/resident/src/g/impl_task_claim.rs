use crate::a::claimed::CLAIMED;
use crate::b::claim_error_task::ClaimErrorTask;
use crate::a::enqueued::ENQUEUED;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
use log::debug;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::TryLockError;
use std::sync::atomic::Ordering;
use crate::b::claim_error_task::ClaimErrorTask::Busy;
use crate::b::claim_error_task::ClaimErrorTask::NotEnqueued;
use std::sync::TryLockError::Poisoned;
use std::sync::TryLockError::WouldBlock;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl<D, T, E> Task<D, T, E> {
    /// Moves the task data out and marks the task Claimed. Exactly one caller can win.
    pub(crate) fn claim(&self) -> Result<D, ClaimErrorTask> {
        let mut guard = match self.inner.payload.try_lock() {
            Ok(guard) => guard,
            Err(Poisoned(poisoned)) => poisoned.into_inner(),
            Err(WouldBlock) => {
                debug!("claim failed: payload compartment busy");
                return Err(Busy);
            }
        };
        if let Err(raw) = self
            .inner
            .state
            .compare_exchange(ENQUEUED, CLAIMED, AcqRel, Acquire)
        {
            let error = match TaskState::from_raw(raw) {
                TaskState::Cancelled => ClaimErrorTask::Cancelled,
                other => NotEnqueued(other),
            };
            debug!("claim failed: {error:?}");
            return Err(error);
        }
        match guard.take() {
            Some(data) => {
                debug!("claim succeeded");
                Ok(data)
            }
            None => {
                unreachable!("task data vanished while the compartment lock was held")
            }
        }
    }
}
