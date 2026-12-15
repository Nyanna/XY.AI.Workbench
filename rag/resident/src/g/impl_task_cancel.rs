use crate::a::cancelled::CANCELLED;
use crate::d::completion_notifier::CompletionNotifier;
use crate::a::enqueued::ENQUEUED;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
use log::debug;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl<D, T, E> Task<D, T, E> {
    /// Cancels a task that is still Enqueued. Returns whether the cancellation took effect.
    pub(crate) fn cancel(&self) -> bool {
        match self
            .inner
            .state
            .compare_exchange(ENQUEUED, CANCELLED, AcqRel, Acquire)
        {
            Ok(_) => {
                self.inner.notifier.notify_all();
                debug!("cancel succeeded");
                true
            }
            Err(raw) => {
                debug!("cancel failed: task is {:?}", TaskState::from_raw(raw));
                false
            }
        }
    }
}
