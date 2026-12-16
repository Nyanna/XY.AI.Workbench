use std::sync::atomic::Ordering::SeqCst;
use crate::b::task_context::TaskContext;

impl<E> TaskContext<E> {
    pub(crate) fn open_operations(&self) -> usize {
        self.open.load(SeqCst)
    }
}
