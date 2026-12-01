use crate::e::task_inner::TaskInner;
use std::sync::Arc;

/// Cheaply clonable handle to one task; clones refer to the same task.
pub(crate) struct Task<D, T, E> {
    pub(crate) inner: Arc<TaskInner<D, T, E>>,
}

#[cfg(test)]
#[path = "test/task.rs"]
mod tests;
