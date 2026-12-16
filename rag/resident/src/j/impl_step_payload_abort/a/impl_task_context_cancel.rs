use std::sync::atomic::Ordering::SeqCst;
use crate::b::task_context::TaskContext;

impl<E> TaskContext<E> {
    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, SeqCst);
    }
}
