use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use crate::a::output_handle::OutputHandle;
use std::clone::Clone;
use std::sync::Arc;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    pub(crate) fn output_handle(&self) -> OutputHandle<T> {
        OutputHandle {
            cell: Arc::clone(&self.output),
        }
    }
}
