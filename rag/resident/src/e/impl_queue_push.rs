use crate::b::channels::Channels;
use crate::b::item::Item;
use crate::c::node_queue::NodeQueue;
use crate::a::notifier_queue::NotifierQueue;
use crate::a::pending_queue::PENDINGQueue;
use crate::d::queue::Queue;
use crate::c::ticket::Ticket;
use crossbeam::epoch::Atomic;
use crossbeam::epoch::Owned;
use crossbeam::epoch::Shared;
use crossbeam::epoch;
use std::cell::UnsafeCell;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU8;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::Release;
use std::sync::atomic::Ordering::SeqCst;
use crossbeam::epoch::pin;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    /// Enqueue at the tail.
    pub(crate) fn push(&self, meta: M, payload: P) -> Ticket<M, P, R, E> {
        let item = Arc::new(Item {
            meta,
            state: AtomicU8::new(PENDINGQueue),
            payload: UnsafeCell::new(Some(payload)),
            result: UnsafeCell::new(None),
            result_taken: AtomicBool::new(false),
            notifier: NotifierQueue::new(),
        });
        self.pending.fetch_add(1, SeqCst);
        {
            let guard = &pin();
            let mut new = Owned::new(NodeQueue {
                item: Some(item.clone()),
                next: Atomic::null(),
            });
            loop {
                let tail = self.tail.load(Acquire, guard);
                let tail_ref = unsafe { tail.deref() };
                let next = tail_ref.next.load(Acquire, guard);
                if !next.is_null() {
                    let _ = self
                        .tail
                        .compare_exchange(tail, next, Release, Relaxed, guard);
                    continue;
                }
                match tail_ref
                    .next
                    .compare_exchange(Shared::null(), new, Release, Relaxed, guard)
                {
                    Ok(linked) => {
                        let _ = self
                            .tail
                            .compare_exchange(tail, linked, Release, Relaxed, guard);
                        break;
                    }
                    Err(err) => new = err.new,
                }
            }
        }
        self.channels.available.bump();
        Ticket { item }
    }
}
