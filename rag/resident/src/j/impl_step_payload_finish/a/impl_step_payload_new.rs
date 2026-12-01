use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::i::step_payload::StepPayload;
use crate::b::task_context::TaskContext;
use std::clone::Clone;
use std::sync::Arc;
use std::vec::Vec;

impl<M, O, I, T, D, E> StepPayload<M, O, I, T, D, E> {
    /// A non-empty `rest` sets `ends_chain` of the node to false; otherwise the flag is kept.
    pub(crate) fn new(
        mut node: OperationNode<O, I, T, D, E>,
        context: Arc<TaskContext<E>>,
        rest: Vec<PlannedStep<M, O, I, T, D, E>>,
    ) -> Self {
        if !rest.is_empty() {
            node.set_ends_chain(false);
        }
        Self { node, context, rest }
    }
}
