use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use crate::a::task_id::TaskId;
use std::clone::Clone;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    pub(crate) fn task_id(&self) -> TaskId {
        self.task_id
    }
}
