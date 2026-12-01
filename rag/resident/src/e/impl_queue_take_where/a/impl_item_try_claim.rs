use crate::b::item::Item;
use crate::a::pending_queue::PENDINGQueue;
use crate::a::running::RUNNING;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::SeqCst;

impl<M, P, R, E> Item<M, P, R, E> {
    pub(crate) fn try_claim(&self) -> bool {
        self.state.compare_exchange(PENDINGQueue, RUNNING, SeqCst, Relaxed).is_ok()
    }
}
