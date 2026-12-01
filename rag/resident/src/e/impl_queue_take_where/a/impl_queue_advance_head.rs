use crate::b::item::Item;
use crate::c::node_queue::NodeQueue;
use crate::a::pending_queue::PENDINGQueue;
use crate::d::queue::Queue;
use crossbeam::epoch::Guard;
use std::cmp::PartialEq;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::Release;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    /// Retire leading nodes whose items are no longer Pending.
    pub(crate) fn advance_head(&self, guard: &Guard) {
        loop {
            let head = self.head.load(Acquire, guard);
            let next = unsafe { head.deref() }.next.load(Acquire, guard);
            let Some(next_ref) = (unsafe { next.as_ref() }) else {
                return;
            };
            if let Some(item) = next_ref.item.as_ref() {
                if item.state() == PENDINGQueue {
                    return;
                }
            }
            let tail = self.tail.load(Acquire, guard);
            if tail == head {
                let _ = self.tail.compare_exchange(head, next, Release, Relaxed, guard);
            }
            if self.head.compare_exchange(head, next, Release, Relaxed, guard).is_ok() {
                unsafe { guard.defer_destroy(head) };
            }
        }
    }
}
