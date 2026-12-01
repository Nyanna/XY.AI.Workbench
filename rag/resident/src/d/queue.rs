use crate::b::channels::Channels;
use crate::c::node_queue::NodeQueue;
use crossbeam::epoch::Atomic;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

/// Take-based work queue: `push` returns a `Ticket`, consumers `take`/`take_where` a `Claim`.
/// This is the only queue of the engine; it carries tasks and operations alike. The user-facing
/// task lifecycle lives in `Task`, not here.
pub(crate) struct Queue<M, P, R, E> {
    pub(crate) head: Atomic<NodeQueue<M, P, R, E>>,
    pub(crate) tail: Atomic<NodeQueue<M, P, R, E>>,
    pub(crate) pending: AtomicUsize,
    pub(crate) channels: Arc<Channels>,
}
