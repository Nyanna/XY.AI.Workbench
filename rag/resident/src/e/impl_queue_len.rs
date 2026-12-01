use crate::d::queue::Queue;
use std::marker::Send;
use std::marker::Sync;
use std::sync::atomic::Ordering::SeqCst;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    /// Number of Pending items.
    pub(crate) fn len(&self) -> usize {
        self.pending.load(SeqCst)
    }
}
