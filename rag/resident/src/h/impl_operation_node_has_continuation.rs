use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use std::clone::Clone;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    pub(crate) fn has_continuation(&self) -> bool {
        self.continuation.is_some()
    }
}
