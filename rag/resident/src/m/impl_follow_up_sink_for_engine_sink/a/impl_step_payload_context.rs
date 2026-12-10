use crate::i::step_payload::StepPayload;
use crate::b::task_context::TaskContext;
use std::clone::Clone;
use std::sync::Arc;

impl<M, O, I, T, D, E> StepPayload<M, O, I, T, D, E> {
    pub(crate) fn context(&self) -> &Arc<TaskContext<E>> {
        &self.context
    }
}
