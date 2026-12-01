use crate::b::item::Item;
use crossbeam::epoch::Atomic;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct NodeQueue<M, P, R, E> {
    pub(crate) item: Option<Arc<Item<M, P, R, E>>>,
    pub(crate) next: Atomic<NodeQueue<M, P, R, E>>,
}
