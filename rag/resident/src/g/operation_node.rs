use crate::g::continuation_handler::ContinuationHandler;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use std::option::Option;
use std::sync::Arc;
use std::sync::OnceLock;

/// O = operation, I = input, T = output (= task result type), D = task data, E = task error.
pub(crate) struct OperationNode<O, I, T, D, E> {
    pub(crate) task_id: TaskId,
    pub(crate) operation: O,
    pub(crate) input: I,
    pub(crate) output: Arc<OnceLock<T>>,
    pub(crate) materialize: bool,
    pub(crate) task: Task<D, T, E>,
    pub(crate) continuation: Option<ContinuationHandler<O, I, T, D, E>>,
    pub(crate) ends_chain: bool,
}
