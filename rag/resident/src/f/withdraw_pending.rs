use crate::c::claim_queue::ClaimQueue;
use crate::d::queue::Queue;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::ops::FnMut;
use std::option::Option::Some;

/// Claims and drops (-> Abandoned) every Pending item accepted by `matches`. Returns the count.
pub(crate) fn withdraw_pending<M, P, R, E>(
    queue: &Queue<M, P, R, E>,
    mut matches: impl FnMut(&M) -> bool,
) -> usize
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static,
{
    let mut removed = 0;
    while let Some(claim) = queue.take_where(&mut matches) {
        drop(claim);
        removed += 1;
    }
    removed
}
