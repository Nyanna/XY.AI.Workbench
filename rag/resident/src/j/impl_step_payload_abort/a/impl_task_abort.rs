use crate::a::cancelled::CANCELLED;
use crate::a::claimed::CLAIMED;
use crate::d::completion_notifier::CompletionNotifier;
use crate::a::enqueued::ENQUEUED;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::lock::lock;
use std::mem::drop;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl<D, T, E> Task<D, T, E> {
    pub(crate) fn abort(&self) -> bool {
        let guard = lock(&self.inner.payload);
        let mut state = self.inner.state.load(Acquire);
        loop {
            if state != ENQUEUED && state != CLAIMED {
                return false;
            }
            match self
                .inner
                .state
                .compare_exchange_weak(
                    state,
                    CANCELLED,
                    AcqRel,
                    Acquire,
                )
            {
                Ok(_) => break,
                Err(actual) => state = actual,
            }
        }
        drop(guard);
        self.inner.notifier.notify_all();
        true
    }
}

#[cfg(test)]
#[path = "test/impl_task_abort.rs"]
mod tests;
