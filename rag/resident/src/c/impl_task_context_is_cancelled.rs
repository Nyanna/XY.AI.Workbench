use crate::b::task_context::TaskContext;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl<E> TaskContext<E> {
    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancelled.load(SeqCst)
    }
}
