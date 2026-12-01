use crate::b::addon_error::AddonError;
use crate::g::enqueue::Enqueue;
use crate::a::enqueue_error::EnqueueError;
use crate::b::follow_up::FollowUp;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use std::ops::FnMut;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Enqueues `first`, waits, asks `next` for the following task (None stops), and repeats.
pub(crate) async fn cascade<D, T, E, F>(
    q: &dyn Enqueue<D, T, E>,
    first: FollowUp<D>,
    mut next: F,
) -> Result<Vec<Task<D, T, E>>, AddonError>
where
    F: FnMut(Result<&T, TaskError<&E>>) -> Option<FollowUp<D>>,
{
    let mut handles: Vec<Task<D, T, E>> = Vec::new();
    let mut current = first;
    loop {
        let task = q.enqueue(current.data, current.params)?;
        let index = handles.len();
        handles.push(task);
        let following = next(handles[index].wait().await);
        match following {
            Some(item) => current = item,
            None => return Ok(handles),
        }
    }
}
