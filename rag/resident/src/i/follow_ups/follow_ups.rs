use crate::b::addon_error::AddonError;
use crate::g::enqueue::Enqueue;
use crate::b::follow_up::FollowUp;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::i::follow_ups::a::enqueue_all::enqueue_all;
use std::ops::FnOnce;
use std::result::Result;
use std::vec::Vec;

/// Waits for `parent`, lets `derive` build follow-ups from its result, then enqueues them.
pub(crate) async fn follow_ups<D, T, E, F>(
    q: &dyn Enqueue<D, T, E>,
    parent: &Task<D, T, E>,
    derive: F,
) -> Result<Vec<Task<D, T, E>>, AddonError>
where
    F: FnOnce(Result<&T, TaskError<&E>>) -> Vec<FollowUp<D>>,
{
    let items = derive(parent.wait().await);
    enqueue_all(q, items)
}
