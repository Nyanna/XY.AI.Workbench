use crate::b::task_context::TaskContext;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl<E> TaskContext<E> {
    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, SeqCst);
    }
}
