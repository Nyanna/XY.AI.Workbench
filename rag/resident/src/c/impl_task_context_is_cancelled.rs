use std::sync::atomic::Ordering::SeqCst;
use crate::b::task_context::TaskContext;

impl<E> TaskContext<E> {
    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancelled.load(SeqCst)
    }
}
