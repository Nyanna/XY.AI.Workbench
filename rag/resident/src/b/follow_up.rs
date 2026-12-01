use crate::a::task_params::TaskParams;
use std::clone::Clone;

/// A derived task, not yet enqueued.
#[derive(Debug, Clone)]
pub(crate) struct FollowUp<D> {
    pub(crate) data: D,
    pub(crate) params: TaskParams,
}
