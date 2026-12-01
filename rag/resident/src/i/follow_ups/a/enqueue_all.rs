use crate::b::addon_error::AddonError;
use crate::g::enqueue::Enqueue;
use crate::a::enqueue_error::EnqueueError;
use crate::b::follow_up::FollowUp;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Enqueues every follow-up in order; stops at the first enqueue error.
pub(crate) fn enqueue_all<D, T, E>(
    q: &dyn Enqueue<D, T, E>,
    items: Vec<FollowUp<D>>,
) -> Result<Vec<Task<D, T, E>>, AddonError> {
    let mut handles = Vec::with_capacity(items.len());
    for item in items {
        handles.push(q.enqueue(item.data, item.params)?);
    }
    Ok(handles)
}
