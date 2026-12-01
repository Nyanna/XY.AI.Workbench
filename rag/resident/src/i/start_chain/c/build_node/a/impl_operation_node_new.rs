use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use log::debug;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::OnceLock;

impl<O, I, T, D, E> OperationNode<O, I, T, D, E>
where
    O: HasResourceRequirements + HasOperationKind, {
    /// Logs one debug record with task ID, operation kind, resource kind and materialization flag.
    pub(crate) fn new(
        task_id: TaskId,
        operation: O,
        input: I,
        materialize: bool,
        task: Task<D, T, E>,
    ) -> Self {
        debug!(
            "operation node created: task_id={} operation_kind={:?} resource_kind={:?} materialize={}",
            task_id, operation.operation_kind(), operation.resource_requirements()
            .kind(), materialize
        );
        Self {
            task_id,
            operation,
            input,
            output: Arc::new(OnceLock::new()),
            materialize,
            task,
            continuation: None,
            ends_chain: true,
        }
    }
}
