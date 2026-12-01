use crate::b::task_context::TaskContext;
use std::option::Option;

impl<E> TaskContext<E> {
    pub(crate) fn first_error(&self) -> Option<&E> {
        self.first_error.get()
    }
}
