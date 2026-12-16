use crate::b::task_context::TaskContext;
use std::sync::atomic::Ordering;

impl<E> TaskContext<E> {
    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}
