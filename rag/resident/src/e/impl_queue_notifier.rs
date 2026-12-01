use crate::a::channel::Channel;
use crate::b::channels::Channels;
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
    pub(crate) fn notifier(&self, ch: Channel) -> &NotifierQueue {
        match ch {
            Channel::Available => &self.channels.available,
            Channel::Completed => &self.channels.completed,
        }
    }
}
