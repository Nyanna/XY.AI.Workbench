use crate::b::task_context::TaskContext;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl<E> TaskContext<E> {
    pub(crate) fn register_follow_ups(&self, n: usize) {
        if n > 0 {
            self.open.fetch_add(n, SeqCst);
        }
    }
}

#[cfg(test)]
#[path = "test/impl_task_context_register_follow_ups.rs"]
mod tests;
