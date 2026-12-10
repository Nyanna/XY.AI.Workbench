use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use std::clone::Clone;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    pub(crate) fn materialize(&self) -> bool {
        self.materialize
    }
}

#[cfg(test)]
#[path = "test/impl_operation_node_materialize.rs"]
mod tests;
