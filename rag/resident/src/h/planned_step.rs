use crate::g::operation_node::OperationNode;

/// A planned successor: its queue placement (opaque here) and its node.
pub(crate) struct PlannedStep<M, O, I, T, D, E> {
    pub(crate) placement: M,
    pub(crate) node: OperationNode<O, I, T, D, E>,
}
