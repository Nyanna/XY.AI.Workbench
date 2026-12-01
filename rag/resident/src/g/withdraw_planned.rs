use crate::d::queue::Queue;
use crate::b::task_context::TaskContext;
use crate::f::withdraw_pending::withdraw_pending;
use std::marker::Send;
use std::marker::Sync;
use std::ops::FnMut;

/// `withdraw_pending`, plus one `complete_operation()` on `context` per removed item.
pub(crate) fn withdraw_planned<M, P, R, E, X>(
    queue: &Queue<M, P, R, E>,
    matches: impl FnMut(&M) -> bool,
    context: &TaskContext<X>,
) -> usize
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static,
{
    let removed = withdraw_pending(queue, matches);
    for _ in 0..removed {
        context.complete_operation();
    }
    removed
}
