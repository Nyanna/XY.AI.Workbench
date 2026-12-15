use crate::a::abandoned::ABANDONED;
use crate::b::item::Item;
use crate::c::node_queue::NodeQueue;
use crate::a::notifier_queue::NotifierQueue;
use crate::a::pending_queue::PENDINGQueue;
use crate::d::queue::Queue;
use crossbeam::epoch;
use std::mem::drop;
use std::ops::Drop;
use std::option::Option::Some;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::SeqCst;
use crossbeam::epoch::unprotected;

impl<M, P, R, E> Drop for Queue<M, P, R, E> {
    fn drop(&mut self) {
        unsafe {
            let guard = unprotected();
            let mut cur = self.head.load(Relaxed, guard);
            while !cur.is_null() {
                let owned = cur.into_owned();
                let next = owned.next.load(Relaxed, guard);
                if let Some(item) = owned.item.as_ref() {
                    if item
                        .state
                        .compare_exchange(PENDINGQueue, ABANDONED, SeqCst, Relaxed)
                        .is_ok()
                    {
                        drop((*item.payload.get()).take());
                        item.notifier.bump();
                    }
                }
                drop(owned);
                cur = next;
            }
        }
    }
}
