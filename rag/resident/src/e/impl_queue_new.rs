use crate::b::channels::Channels;
use crate::b::item::Item;
use crate::c::node_queue::NodeQueue;
use crate::a::notifier_queue::NotifierQueue;
use crate::d::queue::Queue;
use crossbeam::epoch::Atomic;
use crossbeam::epoch::Owned;
use crossbeam::epoch;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::Relaxed;
use crossbeam::epoch::unprotected;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    pub(crate) fn new() -> Self {
        let sentinel = Owned::new(NodeQueue {
            item: None,
            next: Atomic::null(),
        });
        let guard = unsafe { unprotected() };
        let sentinel = sentinel.into_shared(guard);
        let head = Atomic::null();
        let tail = Atomic::null();
        head.store(sentinel, Relaxed);
        tail.store(sentinel, Relaxed);
        Queue {
            head,
            tail,
            pending: AtomicUsize::new(0),
            channels: Arc::new(Channels {
                available: NotifierQueue::new(),
                completed: NotifierQueue::new(),
            }),
        }
    }
}
