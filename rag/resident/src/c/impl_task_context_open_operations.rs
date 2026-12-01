use crate::b::task_context::TaskContext;
use std::sync::atomic::Ordering;

impl<E> TaskContext<E> {
    pub(crate) fn open_operations(&self) -> usize {
        self.open.load(Ordering::SeqCst)
    }
}
