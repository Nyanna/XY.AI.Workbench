use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use std::clone::Clone;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    pub(crate) fn with_ends_chain(mut self, ends_chain: bool) -> Self {
        self.ends_chain = ends_chain;
        self
    }
}
