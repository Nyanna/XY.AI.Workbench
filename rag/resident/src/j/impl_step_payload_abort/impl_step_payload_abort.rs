use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use std::clone::Clone;

impl<M, O, I, T, D, E> StepPayload<M, O, I, T, D, E> {
    pub(crate) fn abort(&mut self) -> bool {
        self.context.cancel();
        self.rest.clear();
        let aborted = self.node.task().abort();
        self.context.complete_operation();
        aborted
    }
}
