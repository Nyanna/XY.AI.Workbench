use crate::a::channel::Channel;
use crate::a::notifier_queue::NotifierQueue;
use crate::d::queue::Queue;
use std::marker::Send;
use std::marker::Sync;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    /// Current event counter of a channel.
    pub(crate) fn epoch(&self, ch: Channel) -> u64 {
        self.notifier(ch).epoch()
    }
}
