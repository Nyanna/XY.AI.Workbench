use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use std::clone::Clone;
use std::result::Result;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    /// Sets the output once; a later call returns the rejected value unchanged.
    pub(crate) fn set_output(&self, value: T) -> Result<(), T> {
        self.output.set(value)
    }
}
