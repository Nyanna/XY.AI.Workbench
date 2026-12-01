use crate::b::channels::Channels;
use crate::b::item::Item;
use std::option::Option;
use std::sync::Arc;

/// Exclusive consumer-side ownership of one Running item.
pub(crate) struct ClaimQueue<M, P, R, E> {
    pub(crate) item: Arc<Item<M, P, R, E>>,
    pub(crate) payload: Option<P>,
    pub(crate) channels: Arc<Channels>,
    pub(crate) done: bool,
}
