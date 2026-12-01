use crate::g::operation_node::OperationNode;
use crate::h::planned_step::PlannedStep;
use crate::b::task_context::TaskContext;
use std::sync::Arc;
use std::vec::Vec;

/// One queue entry: a node, the context of its task and the planned rest of its chain.
pub(crate) struct StepPayload<M, O, I, T, D, E> {
    pub(crate) node: OperationNode<O, I, T, D, E>,
    pub(crate) context: Arc<TaskContext<E>>,
    pub(crate) rest: Vec<PlannedStep<M, O, I, T, D, E>>,
}
