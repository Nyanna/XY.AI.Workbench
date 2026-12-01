use crate::g::chain_input::ChainInput;
use crate::b::task_context::TaskContext;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::sync::Arc;

/// Builds the operation of one step from that step's actual input and the task context.
pub(crate) type StepFactory<O, E> = Arc<
    dyn Fn(&ChainInput, &Arc<TaskContext<E>>) -> O + Send + Sync,
>;
