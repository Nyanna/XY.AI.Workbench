use crate::a::enqueue_error::EnqueueError;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

/// Normal enqueue path, implemented by the queue.
pub(crate) trait Enqueue<D, T, E>: Send + Sync {
    fn enqueue(
        &self,
        data: D,
        params: TaskParams,
    ) -> Result<Task<D, T, E>, EnqueueError>;
}
