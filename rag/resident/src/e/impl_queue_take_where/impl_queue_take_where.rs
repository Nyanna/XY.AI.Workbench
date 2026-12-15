use crate::b::channels::Channels;
use crate::c::claim_queue::ClaimQueue;
use crate::b::item::Item;
use crate::c::node_queue::NodeQueue;
use crate::a::pending_queue::PENDINGQueue;
use crate::d::queue::Queue;
use crossbeam::epoch;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::ops::FnMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::sync::atomic::Ordering::Acquire;
use std::sync::atomic::Ordering::SeqCst;
use crossbeam::epoch::pin;

impl<M, P, R, E> Queue<M, P, R, E>
where
    M: Send + Sync + 'static,
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static, {
    /// Claim the oldest Pending item accepted by `pred`.
    pub(crate) fn take_where<F: FnMut(&M) -> bool>(
        &self,
        mut pred: F,
    ) -> Option<ClaimQueue<M, P, R, E>> {
        let guard = &pin();
        let head = self.head.load(Acquire, guard);
        let mut cur = unsafe { head.deref() }.next.load(Acquire, guard);
        while let Some(node) = unsafe { cur.as_ref() } {
            if let Some(item) = node.item.as_ref() {
                if item.state() == PENDINGQueue && pred(&item.meta) && item.try_claim() {
                    self.pending.fetch_sub(1, SeqCst);
                    let payload = unsafe { (*item.payload.get()).take() };
                    let claim = ClaimQueue {
                        item: item.clone(),
                        payload,
                        channels: self.channels.clone(),
                        done: false,
                    };
                    self.advance_head(guard);
                    return Some(claim);
                }
            }
            cur = node.next.load(Acquire, guard);
        }
        self.advance_head(guard);
        None
    }
}
