use crate::a::channel::Channel;
use crate::a::notifier_queue::NotifierQueue;
use crate::d::queue::Queue;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::time::Duration;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    /// Block until the channel epoch differs from `seen` or the timeout expires.
    pub(crate) fn wait_change(&self, ch: Channel, seen: u64, timeout: Option<Duration>) -> u64 {
        self.notifier(ch).wait_change(seen, timeout)
    }
}
