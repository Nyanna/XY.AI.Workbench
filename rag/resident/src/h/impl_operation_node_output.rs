use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use std::clone::Clone;
use std::option::Option;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    pub(crate) fn output(&self) -> Option<&T> {
        self.output.get()
    }
}
