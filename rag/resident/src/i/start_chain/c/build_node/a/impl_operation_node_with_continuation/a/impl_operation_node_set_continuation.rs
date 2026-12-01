use crate::g::continuation_handler::ContinuationHandler;
use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use std::clone::Clone;
use std::option::Option::Some;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    /// Attaches a handler, replacing any previous one.
    pub(crate) fn set_continuation(&mut self, handler: ContinuationHandler<O, I, T, D, E>) {
        self.continuation = Some(handler);
    }
}
