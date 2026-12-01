use crate::c::claim_queue::ClaimQueue;
use crate::d::queue::Queue;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    /// Claim the oldest Pending item.
    pub(crate) fn take(&self) -> Option<ClaimQueue<M, P, R, E>> {
        self.take_where(|_| true)
    }
}
