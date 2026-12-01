use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;

impl<E> TaskContext<E> {
    pub(crate) fn id(&self) -> TaskId {
        self.id
    }
}
