use crate::g::continuation_handler::ContinuationHandler;
use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use std::clone::Clone;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E> {
    pub(crate) fn with_continuation(
        mut self,
        handler: ContinuationHandler<O, I, T, D, E>,
    ) -> Self {
        self.set_continuation(handler);
        self
    }
}
