use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::sync::Arc;
use std::vec::Vec;

/// Creates zero or more follow-up nodes from the output and the task context.
pub(crate) type ContinuationHandler<O, I, T, D, E> = Arc<
    dyn Fn(&T, &Task<D, T, E>) -> Vec<OperationNode<O, I, T, D, E>> + Send + Sync,
>;
