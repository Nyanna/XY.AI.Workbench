use crate::b::task_context::TaskContext;

impl<E> TaskContext<E> {
    pub(crate) fn priority(&self) -> i32 {
        self.priority
    }
}
