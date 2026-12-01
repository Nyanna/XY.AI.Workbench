use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;

/// Node type of the reference path.
pub(crate) type PlannedNode<I, T, D, E> = OperationNode<PlannedOperation, I, T, D, E>;
