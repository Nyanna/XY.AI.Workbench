use crate::b::task_context::TaskContext;

impl<E> TaskContext<E> {
    pub(crate) fn priority(&self) -> i32 {
        self.priority
    }
}

#[cfg(test)]
#[path = "test/impl_task_context_priority.rs"]
mod tests;
