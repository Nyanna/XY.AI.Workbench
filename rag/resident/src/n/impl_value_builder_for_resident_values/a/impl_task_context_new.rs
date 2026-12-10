use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

impl<E> TaskContext<E> {
    pub(crate) fn new(id: TaskId, priority: i32, initial_open: usize) -> Arc<Self> {
        Arc::new(Self {
            id,
            priority,
            open: AtomicUsize::new(initial_open),
            cancelled: AtomicBool::new(false),
            first_error: OnceLock::new(),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_task_context_new.rs"]
mod tests;
